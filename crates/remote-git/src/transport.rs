//! Git over HTTPS for libgit2 without OpenSSL or curl: libgit2 speaks the protocol,
//! `ureq` with rustls carries it.
//!
//! The transport has its own scheme (see [`address`]), so it replaces nothing of
//! libgit2's. Use anonymous remotes with it: the scheme must not end up in a repository's
//! config, where other clients would read it.

use std::cell::RefCell;
use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use base64::prelude::{BASE64_STANDARD, Engine};
use git2::transport::{
    Service, SmartSubtransport, SmartSubtransportStreamWithContext, Transport, TransportContext,
};
use git2::{Cred, CredentialType, Error, ErrorClass, ErrorCode, RemoteCallbacks};
use ureq::http::{HeaderValue, Request, Uri, header};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, BodyReader, SendBody};

const PREFIX: &str = "studio+";

/// A request body longer than this goes to a file, when there is a folder for it.
const IN_MEMORY: usize = 1024 * 1024;

type Listener = Box<dyn FnMut(u64)>;

thread_local! {
    static SPOOL: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static SENT: RefCell<Option<Listener>> = const { RefCell::new(None) };
}

/// Runs `push` with long request bodies kept in files under `folder`, not in memory: a
/// push carries the whole pack. `sent` is told, as a long body goes over the network, how
/// much of it has gone.
pub(crate) fn spooled<T>(
    folder: PathBuf,
    sent: &mut dyn FnMut(u64),
    push: impl FnOnce() -> T,
) -> T {
    /// Forgets the listener before its borrow ends, also when `push` panics.
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            SPOOL.set(None);
            SENT.set(None);
        }
    }
    let sent: *mut dyn FnMut(u64) = sent;
    // SAFETY: only the lifetime is widened. The pointer is used on this thread alone, while
    // `push` runs, and `Clear` drops it before this function returns.
    let sent: *mut (dyn FnMut(u64) + 'static) = unsafe { std::mem::transmute(sent) };
    let _clear = Clear;
    SPOOL.set(Some(folder));
    SENT.set(Some(Box::new(move |bytes| unsafe { (*sent)(bytes) })));
    push()
}

/// A body file that says how far it has been read, which is how far it has been sent.
struct Counted<'a> {
    file: &'a File,
    read: u64,
}

impl Read for Counted<'_> {
    fn read(&mut self, block: &mut [u8]) -> io::Result<usize> {
        let n = self.file.read(block)?;
        self.read += n as u64;
        SENT.with_borrow_mut(|sent| {
            if let Some(sent) = sent {
                sent(self.read);
            }
        });
        Ok(n)
    }
}

enum Body {
    Memory(Vec<u8>),
    File(File, PathBuf),
}

impl Body {
    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        match self {
            Body::File(file, _) => file.write_all(bytes),
            Body::Memory(held) => {
                held.extend_from_slice(bytes);
                if held.len() <= IN_MEMORY {
                    return Ok(());
                }
                let Some(folder) = SPOOL.with_borrow(Clone::clone) else {
                    return Ok(());
                };
                static COUNT: AtomicU64 = AtomicU64::new(0);
                fs::create_dir_all(&folder)?;
                let n = COUNT.fetch_add(1, Ordering::Relaxed);
                let path = folder.join(format!("request-{}-{n}", std::process::id()));
                let mut file = File::options()
                    .read(true)
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(&path)?;
                file.write_all(held)?;
                *self = Body::File(file, path);
                Ok(())
            }
        }
    }
}

impl Drop for Body {
    fn drop(&mut self) {
        if let Body::File(_, path) = self {
            // What is left is removed when the folder is next opened.
            let _ = fs::remove_file(path);
        }
    }
}

/// The address to give an anonymous remote for the repository at `url`. Only HTTPS is
/// accepted, and plain HTTP on this machine. No user, password, query or fragment.
pub fn address(url: &str) -> Result<String, Error> {
    let refuse = |why| Err(Error::new(ErrorCode::Invalid, ErrorClass::Net, why));
    let Ok(uri) = url.parse::<Uri>() else {
        return refuse("not a web address");
    };
    let Some(authority) = uri.authority() else {
        return refuse("not a web address");
    };
    if authority.as_str().contains('@') || uri.query().is_some() || url.contains('#') {
        return refuse("the address must not carry a user, password, query or fragment");
    }
    let local = matches!(authority.host(), "127.0.0.1" | "localhost" | "[::1]");
    match uri.scheme_str() {
        Some("https") => {}
        Some("http") if local => {}
        _ => return refuse("only https addresses are accepted"),
    }
    register()?;
    Ok(format!("{PREFIX}{}", url.trim_end_matches('/')))
}

/// Callbacks for one fetch or push. `token` is asked before each request, and what it
/// returns goes only to the host of the address: redirects are never followed.
pub fn callbacks<'a>(mut token: impl FnMut() -> Option<String> + 'a) -> RemoteCallbacks<'a> {
    let mut callbacks = RemoteCallbacks::new();
    callbacks.credentials(move |_, _, _| match token() {
        // The name GitHub wants beside a token; others ignore it.
        Some(token) => Cred::userpass_plaintext("x-access-token", &token),
        None => Err(Error::from_str("no token")),
    });
    callbacks
}

fn register() -> Result<(), Error> {
    static REGISTERED: OnceLock<Result<(), Error>> = OnceLock::new();
    let registered = REGISTERED.get_or_init(|| {
        ["https", "http"].iter().try_for_each(|scheme| {
            // SAFETY: registration is not thread safe in libgit2; `OnceLock` runs ours
            // once, before any remote of these schemes can exist.
            unsafe {
                git2::transport::register(&format!("{PREFIX}{scheme}"), |remote| {
                    Transport::smart_rpc_with_context(remote, Http)
                })
            }
        })
    });
    match registered {
        Ok(()) => Ok(()),
        Err(error) => Err(Error::new(error.code(), error.class(), error.message())),
    }
}

struct Http;

impl SmartSubtransport<Exchange> for Http {
    fn action(&self, url: &str, service: Service) -> Result<Exchange, Error> {
        let url = url.strip_prefix(PREFIX).unwrap_or(url);
        // The remote's address may have been written by hand: check it again.
        address(url)?;
        Ok(Exchange {
            url: url.trim_end_matches('/').to_owned(),
            service,
            body: Body::Memory(Vec::new()),
            answer: None,
        })
    }

    fn close(&self) -> Result<(), Error> {
        Ok(())
    }
}

/// One request and its answer: what libgit2 writes is sent when it first reads.
struct Exchange {
    url: String,
    service: Service,
    body: Body,
    answer: Option<BodyReader<'static>>,
}

impl SmartSubtransportStreamWithContext for Exchange {
    fn read_with_context(
        &mut self,
        buf: &mut [u8],
        context: &mut TransportContext<'_>,
    ) -> io::Result<usize> {
        if self.answer.is_none() {
            self.answer = Some(self.send(context)?);
        }
        match &mut self.answer {
            Some(answer) => answer.read(buf),
            None => Ok(0),
        }
    }

    fn write_all_with_context(
        &mut self,
        buf: &[u8],
        _: &mut TransportContext<'_>,
    ) -> io::Result<()> {
        self.body.write(buf)
    }
}

impl Exchange {
    fn send(&mut self, context: &mut TransportContext<'_>) -> io::Result<BodyReader<'static>> {
        let (name, listing) = match self.service {
            Service::UploadPackLs => ("git-upload-pack", true),
            Service::UploadPack => ("git-upload-pack", false),
            Service::ReceivePackLs => ("git-receive-pack", true),
            Service::ReceivePack => ("git-receive-pack", false),
        };
        let request = if listing {
            Request::get(format!("{}/info/refs?service={name}", self.url))
        } else {
            Request::post(format!("{}/{name}", self.url))
                .header(
                    header::CONTENT_TYPE,
                    format!("application/x-{name}-request"),
                )
                .header(header::ACCEPT, format!("application/x-{name}-result"))
        };
        let mut request = request
            .header(header::USER_AGENT, "git/2.0 (learning-studio)")
            .body(())
            .map_err(io::Error::other)?;

        // No token is not an error here: a public repository can be read without one.
        let credential = context
            .credentials(&self.url, None, CredentialType::USER_PASS_PLAINTEXT)
            .ok()
            .flatten();
        if let Some((user, token)) = credential.as_ref().and_then(Cred::userpass) {
            let pair = [user, b":", token].concat();
            let mut value =
                HeaderValue::from_str(&format!("Basic {}", BASE64_STANDARD.encode(pair)))
                    .map_err(io::Error::other)?;
            value.set_sensitive(true);
            request.headers_mut().insert(header::AUTHORIZATION, value);
        }

        let agent = agent(&self.url);
        let response = if listing {
            agent.run(request)
        } else {
            let (mut parts, ()) = request.into_parts();
            match &mut self.body {
                Body::Memory(bytes) => agent.run(Request::from_parts(parts, &bytes[..])),
                Body::File(file, _) => {
                    let length = file.stream_position()?;
                    file.rewind()?;
                    parts
                        .headers
                        .insert(header::CONTENT_LENGTH, HeaderValue::from(length));
                    let mut counted = Counted { file, read: 0 };
                    let body = SendBody::from_reader(&mut counted);
                    agent.run(Request::from_parts(parts, body))
                }
            }
        }
        .map_err(|error| io::Error::other(format!("cannot reach the server: {error}")))?;

        match response.status().as_u16() {
            200 => Ok(response.into_body().into_reader()),
            401 | 403 => Err(io::Error::other("the server refused the token")),
            300..=399 => Err(io::Error::other(
                "the server redirected, which is refused: use the repository's own address",
            )),
            status => Err(io::Error::other(format!("the server answered {status}"))),
        }
    }
}

fn agent(url: &str) -> Agent {
    // The system's trust store, so a work or school proxy's certificate is honoured.
    // On Android it needs the app's Java context first, so the bundled roots are used.
    let roots = if cfg!(target_os = "android") {
        RootCerts::WebPki
    } else {
        RootCerts::PlatformVerifier
    };
    let mut config = Agent::config_builder()
        .tls_config(TlsConfig::builder().root_certs(roots).build())
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_recv_response(Some(Duration::from_secs(120)));
    // Plain HTTP is only for this machine: a proxy would see the token.
    if url.starts_with("http:") {
        config = config.proxy(None);
    }
    config.build().new_agent()
}
