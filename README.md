# learning-studio-core

What a learner knows, for the [Learning Studio app](https://github.com/learning-studio-app/learning-studio-app)
and the [plugin](https://github.com/learning-studio-app/learning-studio): the records, the
rules, and the skills and prompts both use.

| Folder | Contents |
| --- | --- |
| `proto/` | The structures |
| `gen/` | Generated Rust, Dart and TypeScript, checked in. Change `proto/` and run `tools/gen.sh`. |
| `crates/core` | Every read, write and rule |
| `crates/wasm` | The same core for the plugin, in Node |
| `skills/`, `prompts/` | One copy of each shared skill and prompt |
| `vectors/` | Example learners and their expected results |

The design is in [docs/DESIGN.md](docs/DESIGN.md).

```sh
cargo test
tools/gen.sh   # needs cargo, node and dart
```
