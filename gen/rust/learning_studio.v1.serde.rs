impl serde::Serialize for Anchor {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.anchor_id.is_empty() {
            len += 1;
        }
        if self.context.is_some() {
            len += 1;
        }
        if !self.source_version.is_empty() {
            len += 1;
        }
        if !self.areas.is_empty() {
            len += 1;
        }
        if !self.quote.is_empty() {
            len += 1;
        }
        if !self.before.is_empty() {
            len += 1;
        }
        if !self.after.is_empty() {
            len += 1;
        }
        if !self.note_id.is_empty() {
            len += 1;
        }
        if !self.ink_file.is_empty() {
            len += 1;
        }
        if !self.topic_ids.is_empty() {
            len += 1;
        }
        if self.created.is_some() {
            len += 1;
        }
        if self.utc_offset_minutes.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Anchor", len)?;
        if !self.anchor_id.is_empty() {
            struct_ser.serialize_field("anchorId", &self.anchor_id)?;
        }
        if let Some(v) = self.context.as_ref() {
            struct_ser.serialize_field("context", v)?;
        }
        if !self.source_version.is_empty() {
            struct_ser.serialize_field("sourceVersion", &self.source_version)?;
        }
        if !self.areas.is_empty() {
            struct_ser.serialize_field("areas", &self.areas)?;
        }
        if !self.quote.is_empty() {
            struct_ser.serialize_field("quote", &self.quote)?;
        }
        if !self.before.is_empty() {
            struct_ser.serialize_field("before", &self.before)?;
        }
        if !self.after.is_empty() {
            struct_ser.serialize_field("after", &self.after)?;
        }
        if !self.note_id.is_empty() {
            struct_ser.serialize_field("noteId", &self.note_id)?;
        }
        if !self.ink_file.is_empty() {
            struct_ser.serialize_field("inkFile", &self.ink_file)?;
        }
        if !self.topic_ids.is_empty() {
            struct_ser.serialize_field("topicIds", &self.topic_ids)?;
        }
        if let Some(v) = self.created.as_ref() {
            struct_ser.serialize_field("created", v)?;
        }
        if let Some(v) = self.utc_offset_minutes.as_ref() {
            struct_ser.serialize_field("utcOffsetMinutes", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Anchor {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "anchor_id",
            "anchorId",
            "context",
            "source_version",
            "sourceVersion",
            "areas",
            "quote",
            "before",
            "after",
            "note_id",
            "noteId",
            "ink_file",
            "inkFile",
            "topic_ids",
            "topicIds",
            "created",
            "utc_offset_minutes",
            "utcOffsetMinutes",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AnchorId,
            Context,
            SourceVersion,
            Areas,
            Quote,
            Before,
            After,
            NoteId,
            InkFile,
            TopicIds,
            Created,
            UtcOffsetMinutes,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "anchorId" | "anchor_id" => Ok(GeneratedField::AnchorId),
                            "context" => Ok(GeneratedField::Context),
                            "sourceVersion" | "source_version" => Ok(GeneratedField::SourceVersion),
                            "areas" => Ok(GeneratedField::Areas),
                            "quote" => Ok(GeneratedField::Quote),
                            "before" => Ok(GeneratedField::Before),
                            "after" => Ok(GeneratedField::After),
                            "noteId" | "note_id" => Ok(GeneratedField::NoteId),
                            "inkFile" | "ink_file" => Ok(GeneratedField::InkFile),
                            "topicIds" | "topic_ids" => Ok(GeneratedField::TopicIds),
                            "created" => Ok(GeneratedField::Created),
                            "utcOffsetMinutes" | "utc_offset_minutes" => Ok(GeneratedField::UtcOffsetMinutes),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Anchor;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Anchor")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Anchor, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut anchor_id__ = None;
                let mut context__ = None;
                let mut source_version__ = None;
                let mut areas__ = None;
                let mut quote__ = None;
                let mut before__ = None;
                let mut after__ = None;
                let mut note_id__ = None;
                let mut ink_file__ = None;
                let mut topic_ids__ = None;
                let mut created__ = None;
                let mut utc_offset_minutes__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AnchorId => {
                            if anchor_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("anchorId"));
                            }
                            anchor_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Context => {
                            if context__.is_some() {
                                return Err(serde::de::Error::duplicate_field("context"));
                            }
                            context__ = map_.next_value()?;
                        }
                        GeneratedField::SourceVersion => {
                            if source_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceVersion"));
                            }
                            source_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Areas => {
                            if areas__.is_some() {
                                return Err(serde::de::Error::duplicate_field("areas"));
                            }
                            areas__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Quote => {
                            if quote__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quote"));
                            }
                            quote__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Before => {
                            if before__.is_some() {
                                return Err(serde::de::Error::duplicate_field("before"));
                            }
                            before__ = Some(map_.next_value()?);
                        }
                        GeneratedField::After => {
                            if after__.is_some() {
                                return Err(serde::de::Error::duplicate_field("after"));
                            }
                            after__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NoteId => {
                            if note_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("noteId"));
                            }
                            note_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InkFile => {
                            if ink_file__.is_some() {
                                return Err(serde::de::Error::duplicate_field("inkFile"));
                            }
                            ink_file__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TopicIds => {
                            if topic_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("topicIds"));
                            }
                            topic_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Created => {
                            if created__.is_some() {
                                return Err(serde::de::Error::duplicate_field("created"));
                            }
                            created__ = map_.next_value()?;
                        }
                        GeneratedField::UtcOffsetMinutes => {
                            if utc_offset_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("utcOffsetMinutes"));
                            }
                            utc_offset_minutes__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Anchor {
                    anchor_id: anchor_id__.unwrap_or_default(),
                    context: context__,
                    source_version: source_version__.unwrap_or_default(),
                    areas: areas__.unwrap_or_default(),
                    quote: quote__.unwrap_or_default(),
                    before: before__.unwrap_or_default(),
                    after: after__.unwrap_or_default(),
                    note_id: note_id__.unwrap_or_default(),
                    ink_file: ink_file__.unwrap_or_default(),
                    topic_ids: topic_ids__.unwrap_or_default(),
                    created: created__,
                    utc_offset_minutes: utc_offset_minutes__,
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Anchor", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Answer {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.check_id.is_empty() {
            len += 1;
        }
        if self.correct {
            len += 1;
        }
        if self.confidence != 0 {
            len += 1;
        }
        if !self.reasoning.is_empty() {
            len += 1;
        }
        if self.attempt != 0 {
            len += 1;
        }
        if self.cued {
            len += 1;
        }
        if self.expected_recall.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Answer", len)?;
        if !self.check_id.is_empty() {
            struct_ser.serialize_field("checkId", &self.check_id)?;
        }
        if self.correct {
            struct_ser.serialize_field("correct", &self.correct)?;
        }
        if self.confidence != 0 {
            let v = Confidence::try_from(self.confidence)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.confidence)))?;
            struct_ser.serialize_field("confidence", &v)?;
        }
        if !self.reasoning.is_empty() {
            struct_ser.serialize_field("reasoning", &self.reasoning)?;
        }
        if self.attempt != 0 {
            struct_ser.serialize_field("attempt", &self.attempt)?;
        }
        if self.cued {
            struct_ser.serialize_field("cued", &self.cued)?;
        }
        if let Some(v) = self.expected_recall.as_ref() {
            struct_ser.serialize_field("expectedRecall", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Answer {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "check_id",
            "checkId",
            "correct",
            "confidence",
            "reasoning",
            "attempt",
            "cued",
            "expected_recall",
            "expectedRecall",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CheckId,
            Correct,
            Confidence,
            Reasoning,
            Attempt,
            Cued,
            ExpectedRecall,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "checkId" | "check_id" => Ok(GeneratedField::CheckId),
                            "correct" => Ok(GeneratedField::Correct),
                            "confidence" => Ok(GeneratedField::Confidence),
                            "reasoning" => Ok(GeneratedField::Reasoning),
                            "attempt" => Ok(GeneratedField::Attempt),
                            "cued" => Ok(GeneratedField::Cued),
                            "expectedRecall" | "expected_recall" => Ok(GeneratedField::ExpectedRecall),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Answer;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Answer")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Answer, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut check_id__ = None;
                let mut correct__ = None;
                let mut confidence__ = None;
                let mut reasoning__ = None;
                let mut attempt__ = None;
                let mut cued__ = None;
                let mut expected_recall__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CheckId => {
                            if check_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("checkId"));
                            }
                            check_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Correct => {
                            if correct__.is_some() {
                                return Err(serde::de::Error::duplicate_field("correct"));
                            }
                            correct__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Confidence => {
                            if confidence__.is_some() {
                                return Err(serde::de::Error::duplicate_field("confidence"));
                            }
                            confidence__ = Some(map_.next_value::<Confidence>()? as i32);
                        }
                        GeneratedField::Reasoning => {
                            if reasoning__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reasoning"));
                            }
                            reasoning__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Cued => {
                            if cued__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cued"));
                            }
                            cued__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedRecall => {
                            if expected_recall__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedRecall"));
                            }
                            expected_recall__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Answer {
                    check_id: check_id__.unwrap_or_default(),
                    correct: correct__.unwrap_or_default(),
                    confidence: confidence__.unwrap_or_default(),
                    reasoning: reasoning__.unwrap_or_default(),
                    attempt: attempt__.unwrap_or_default(),
                    cued: cued__.unwrap_or_default(),
                    expected_recall: expected_recall__,
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Answer", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Area {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.x != 0. {
            len += 1;
        }
        if self.y != 0. {
            len += 1;
        }
        if self.width != 0. {
            len += 1;
        }
        if self.height != 0. {
            len += 1;
        }
        if self.page != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Area", len)?;
        if self.x != 0. {
            struct_ser.serialize_field("x", &self.x)?;
        }
        if self.y != 0. {
            struct_ser.serialize_field("y", &self.y)?;
        }
        if self.width != 0. {
            struct_ser.serialize_field("width", &self.width)?;
        }
        if self.height != 0. {
            struct_ser.serialize_field("height", &self.height)?;
        }
        if self.page != 0 {
            struct_ser.serialize_field("page", &self.page)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Area {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "x",
            "y",
            "width",
            "height",
            "page",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            X,
            Y,
            Width,
            Height,
            Page,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "x" => Ok(GeneratedField::X),
                            "y" => Ok(GeneratedField::Y),
                            "width" => Ok(GeneratedField::Width),
                            "height" => Ok(GeneratedField::Height),
                            "page" => Ok(GeneratedField::Page),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Area;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Area")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Area, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut x__ = None;
                let mut y__ = None;
                let mut width__ = None;
                let mut height__ = None;
                let mut page__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::X => {
                            if x__.is_some() {
                                return Err(serde::de::Error::duplicate_field("x"));
                            }
                            x__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Y => {
                            if y__.is_some() {
                                return Err(serde::de::Error::duplicate_field("y"));
                            }
                            y__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Width => {
                            if width__.is_some() {
                                return Err(serde::de::Error::duplicate_field("width"));
                            }
                            width__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Height => {
                            if height__.is_some() {
                                return Err(serde::de::Error::duplicate_field("height"));
                            }
                            height__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Page => {
                            if page__.is_some() {
                                return Err(serde::de::Error::duplicate_field("page"));
                            }
                            page__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Area {
                    x: x__.unwrap_or_default(),
                    y: y__.unwrap_or_default(),
                    width: width__.unwrap_or_default(),
                    height: height__.unwrap_or_default(),
                    page: page__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Area", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Belief {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.topic_id.is_empty() {
            len += 1;
        }
        if self.mastery != 0. {
            len += 1;
        }
        if self.recall_now.is_some() {
            len += 1;
        }
        if self.state != 0 {
            len += 1;
        }
        if self.calibration.is_some() {
            len += 1;
        }
        if self.declared != 0 {
            len += 1;
        }
        if self.shown != 0 {
            len += 1;
        }
        if !self.reasons.is_empty() {
            len += 1;
        }
        if self.fading.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Belief", len)?;
        if !self.topic_id.is_empty() {
            struct_ser.serialize_field("topicId", &self.topic_id)?;
        }
        if self.mastery != 0. {
            struct_ser.serialize_field("mastery", &self.mastery)?;
        }
        if let Some(v) = self.recall_now.as_ref() {
            struct_ser.serialize_field("recallNow", v)?;
        }
        if self.state != 0 {
            let v = TopicState::try_from(self.state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.state)))?;
            struct_ser.serialize_field("state", &v)?;
        }
        if let Some(v) = self.calibration.as_ref() {
            struct_ser.serialize_field("calibration", v)?;
        }
        if self.declared != 0 {
            let v = Fluency::try_from(self.declared)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.declared)))?;
            struct_ser.serialize_field("declared", &v)?;
        }
        if self.shown != 0 {
            let v = Fluency::try_from(self.shown)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.shown)))?;
            struct_ser.serialize_field("shown", &v)?;
        }
        if !self.reasons.is_empty() {
            struct_ser.serialize_field("reasons", &self.reasons)?;
        }
        if let Some(v) = self.fading.as_ref() {
            struct_ser.serialize_field("fading", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Belief {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "topic_id",
            "topicId",
            "mastery",
            "recall_now",
            "recallNow",
            "state",
            "calibration",
            "declared",
            "shown",
            "reasons",
            "fading",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            TopicId,
            Mastery,
            RecallNow,
            State,
            Calibration,
            Declared,
            Shown,
            Reasons,
            Fading,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "topicId" | "topic_id" => Ok(GeneratedField::TopicId),
                            "mastery" => Ok(GeneratedField::Mastery),
                            "recallNow" | "recall_now" => Ok(GeneratedField::RecallNow),
                            "state" => Ok(GeneratedField::State),
                            "calibration" => Ok(GeneratedField::Calibration),
                            "declared" => Ok(GeneratedField::Declared),
                            "shown" => Ok(GeneratedField::Shown),
                            "reasons" => Ok(GeneratedField::Reasons),
                            "fading" => Ok(GeneratedField::Fading),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Belief;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Belief")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Belief, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut topic_id__ = None;
                let mut mastery__ = None;
                let mut recall_now__ = None;
                let mut state__ = None;
                let mut calibration__ = None;
                let mut declared__ = None;
                let mut shown__ = None;
                let mut reasons__ = None;
                let mut fading__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::TopicId => {
                            if topic_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("topicId"));
                            }
                            topic_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Mastery => {
                            if mastery__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mastery"));
                            }
                            mastery__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RecallNow => {
                            if recall_now__.is_some() {
                                return Err(serde::de::Error::duplicate_field("recallNow"));
                            }
                            recall_now__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value::<TopicState>()? as i32);
                        }
                        GeneratedField::Calibration => {
                            if calibration__.is_some() {
                                return Err(serde::de::Error::duplicate_field("calibration"));
                            }
                            calibration__ = map_.next_value()?;
                        }
                        GeneratedField::Declared => {
                            if declared__.is_some() {
                                return Err(serde::de::Error::duplicate_field("declared"));
                            }
                            declared__ = Some(map_.next_value::<Fluency>()? as i32);
                        }
                        GeneratedField::Shown => {
                            if shown__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shown"));
                            }
                            shown__ = Some(map_.next_value::<Fluency>()? as i32);
                        }
                        GeneratedField::Reasons => {
                            if reasons__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reasons"));
                            }
                            reasons__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Fading => {
                            if fading__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fading"));
                            }
                            fading__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Belief {
                    topic_id: topic_id__.unwrap_or_default(),
                    mastery: mastery__.unwrap_or_default(),
                    recall_now: recall_now__,
                    state: state__.unwrap_or_default(),
                    calibration: calibration__,
                    declared: declared__.unwrap_or_default(),
                    shown: shown__.unwrap_or_default(),
                    reasons: reasons__.unwrap_or_default(),
                    fading: fading__,
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Belief", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Calibration {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.sure != 0 {
            len += 1;
        }
        if self.sure_wrong != 0 {
            len += 1;
        }
        if self.unsure != 0 {
            len += 1;
        }
        if self.unsure_right != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Calibration", len)?;
        if self.sure != 0 {
            struct_ser.serialize_field("sure", &self.sure)?;
        }
        if self.sure_wrong != 0 {
            struct_ser.serialize_field("sureWrong", &self.sure_wrong)?;
        }
        if self.unsure != 0 {
            struct_ser.serialize_field("unsure", &self.unsure)?;
        }
        if self.unsure_right != 0 {
            struct_ser.serialize_field("unsureRight", &self.unsure_right)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Calibration {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sure",
            "sure_wrong",
            "sureWrong",
            "unsure",
            "unsure_right",
            "unsureRight",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Sure,
            SureWrong,
            Unsure,
            UnsureRight,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "sure" => Ok(GeneratedField::Sure),
                            "sureWrong" | "sure_wrong" => Ok(GeneratedField::SureWrong),
                            "unsure" => Ok(GeneratedField::Unsure),
                            "unsureRight" | "unsure_right" => Ok(GeneratedField::UnsureRight),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Calibration;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Calibration")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Calibration, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sure__ = None;
                let mut sure_wrong__ = None;
                let mut unsure__ = None;
                let mut unsure_right__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Sure => {
                            if sure__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sure"));
                            }
                            sure__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SureWrong => {
                            if sure_wrong__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sureWrong"));
                            }
                            sure_wrong__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Unsure => {
                            if unsure__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unsure"));
                            }
                            unsure__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UnsureRight => {
                            if unsure_right__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unsureRight"));
                            }
                            unsure_right__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Calibration {
                    sure: sure__.unwrap_or_default(),
                    sure_wrong: sure_wrong__.unwrap_or_default(),
                    unsure: unsure__.unwrap_or_default(),
                    unsure_right: unsure_right__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Calibration", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ConceptRef {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.course_id.is_empty() {
            len += 1;
        }
        if !self.concept_id.is_empty() {
            len += 1;
        }
        if self.confirmed {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.ConceptRef", len)?;
        if !self.course_id.is_empty() {
            struct_ser.serialize_field("courseId", &self.course_id)?;
        }
        if !self.concept_id.is_empty() {
            struct_ser.serialize_field("conceptId", &self.concept_id)?;
        }
        if self.confirmed {
            struct_ser.serialize_field("confirmed", &self.confirmed)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ConceptRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "course_id",
            "courseId",
            "concept_id",
            "conceptId",
            "confirmed",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CourseId,
            ConceptId,
            Confirmed,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "courseId" | "course_id" => Ok(GeneratedField::CourseId),
                            "conceptId" | "concept_id" => Ok(GeneratedField::ConceptId),
                            "confirmed" => Ok(GeneratedField::Confirmed),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ConceptRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.ConceptRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ConceptRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut course_id__ = None;
                let mut concept_id__ = None;
                let mut confirmed__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CourseId => {
                            if course_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("courseId"));
                            }
                            course_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ConceptId => {
                            if concept_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conceptId"));
                            }
                            concept_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Confirmed => {
                            if confirmed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("confirmed"));
                            }
                            confirmed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ConceptRef {
                    course_id: course_id__.unwrap_or_default(),
                    concept_id: concept_id__.unwrap_or_default(),
                    confirmed: confirmed__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.ConceptRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Confidence {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "CONFIDENCE_UNSPECIFIED",
            Self::Low => "CONFIDENCE_LOW",
            Self::Medium => "CONFIDENCE_MEDIUM",
            Self::High => "CONFIDENCE_HIGH",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for Confidence {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "CONFIDENCE_UNSPECIFIED",
            "CONFIDENCE_LOW",
            "CONFIDENCE_MEDIUM",
            "CONFIDENCE_HIGH",
        ];

        struct GeneratedVisitor;

        impl serde::de::Visitor<'_> for GeneratedVisitor {
            type Value = Confidence;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "CONFIDENCE_UNSPECIFIED" => Ok(Confidence::Unspecified),
                    "CONFIDENCE_LOW" => Ok(Confidence::Low),
                    "CONFIDENCE_MEDIUM" => Ok(Confidence::Medium),
                    "CONFIDENCE_HIGH" => Ok(Confidence::High),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for Context {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.course_id.is_empty() {
            len += 1;
        }
        if !self.course_commit.is_empty() {
            len += 1;
        }
        if !self.lecture_id.is_empty() {
            len += 1;
        }
        if !self.step_id.is_empty() {
            len += 1;
        }
        if !self.paper_id.is_empty() {
            len += 1;
        }
        if self.page != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Context", len)?;
        if !self.course_id.is_empty() {
            struct_ser.serialize_field("courseId", &self.course_id)?;
        }
        if !self.course_commit.is_empty() {
            struct_ser.serialize_field("courseCommit", &self.course_commit)?;
        }
        if !self.lecture_id.is_empty() {
            struct_ser.serialize_field("lectureId", &self.lecture_id)?;
        }
        if !self.step_id.is_empty() {
            struct_ser.serialize_field("stepId", &self.step_id)?;
        }
        if !self.paper_id.is_empty() {
            struct_ser.serialize_field("paperId", &self.paper_id)?;
        }
        if self.page != 0 {
            struct_ser.serialize_field("page", &self.page)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Context {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "course_id",
            "courseId",
            "course_commit",
            "courseCommit",
            "lecture_id",
            "lectureId",
            "step_id",
            "stepId",
            "paper_id",
            "paperId",
            "page",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CourseId,
            CourseCommit,
            LectureId,
            StepId,
            PaperId,
            Page,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "courseId" | "course_id" => Ok(GeneratedField::CourseId),
                            "courseCommit" | "course_commit" => Ok(GeneratedField::CourseCommit),
                            "lectureId" | "lecture_id" => Ok(GeneratedField::LectureId),
                            "stepId" | "step_id" => Ok(GeneratedField::StepId),
                            "paperId" | "paper_id" => Ok(GeneratedField::PaperId),
                            "page" => Ok(GeneratedField::Page),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Context;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Context")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Context, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut course_id__ = None;
                let mut course_commit__ = None;
                let mut lecture_id__ = None;
                let mut step_id__ = None;
                let mut paper_id__ = None;
                let mut page__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CourseId => {
                            if course_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("courseId"));
                            }
                            course_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CourseCommit => {
                            if course_commit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("courseCommit"));
                            }
                            course_commit__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LectureId => {
                            if lecture_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lectureId"));
                            }
                            lecture_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StepId => {
                            if step_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stepId"));
                            }
                            step_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PaperId => {
                            if paper_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("paperId"));
                            }
                            paper_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Page => {
                            if page__.is_some() {
                                return Err(serde::de::Error::duplicate_field("page"));
                            }
                            page__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Context {
                    course_id: course_id__.unwrap_or_default(),
                    course_commit: course_commit__.unwrap_or_default(),
                    lecture_id: lecture_id__.unwrap_or_default(),
                    step_id: step_id__.unwrap_or_default(),
                    paper_id: paper_id__.unwrap_or_default(),
                    page: page__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Context", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Correction {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.claim.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Correction", len)?;
        if !self.claim.is_empty() {
            struct_ser.serialize_field("claim", &self.claim)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Correction {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "claim",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Claim,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "claim" => Ok(GeneratedField::Claim),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Correction;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Correction")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Correction, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut claim__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Claim => {
                            if claim__.is_some() {
                                return Err(serde::de::Error::duplicate_field("claim"));
                            }
                            claim__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Correction {
                    claim: claim__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Correction", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Declared {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.area_id.is_empty() {
            len += 1;
        }
        if self.level != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Declared", len)?;
        if !self.area_id.is_empty() {
            struct_ser.serialize_field("areaId", &self.area_id)?;
        }
        if self.level != 0 {
            let v = Fluency::try_from(self.level)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.level)))?;
            struct_ser.serialize_field("level", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Declared {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "area_id",
            "areaId",
            "level",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AreaId,
            Level,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "areaId" | "area_id" => Ok(GeneratedField::AreaId),
                            "level" => Ok(GeneratedField::Level),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Declared;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Declared")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Declared, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut area_id__ = None;
                let mut level__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AreaId => {
                            if area_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("areaId"));
                            }
                            area_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Level => {
                            if level__.is_some() {
                                return Err(serde::de::Error::duplicate_field("level"));
                            }
                            level__ = Some(map_.next_value::<Fluency>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Declared {
                    area_id: area_id__.unwrap_or_default(),
                    level: level__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Declared", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Event {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.event_id.is_empty() {
            len += 1;
        }
        if self.at.is_some() {
            len += 1;
        }
        if self.source.is_some() {
            len += 1;
        }
        if self.context.is_some() {
            len += 1;
        }
        if !self.topic_ids.is_empty() {
            len += 1;
        }
        if self.utc_offset_minutes.is_some() {
            len += 1;
        }
        if !self.time_zone.is_empty() {
            len += 1;
        }
        if self.what.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Event", len)?;
        if !self.event_id.is_empty() {
            struct_ser.serialize_field("eventId", &self.event_id)?;
        }
        if let Some(v) = self.at.as_ref() {
            struct_ser.serialize_field("at", v)?;
        }
        if let Some(v) = self.source.as_ref() {
            struct_ser.serialize_field("source", v)?;
        }
        if let Some(v) = self.context.as_ref() {
            struct_ser.serialize_field("context", v)?;
        }
        if !self.topic_ids.is_empty() {
            struct_ser.serialize_field("topicIds", &self.topic_ids)?;
        }
        if let Some(v) = self.utc_offset_minutes.as_ref() {
            struct_ser.serialize_field("utcOffsetMinutes", v)?;
        }
        if !self.time_zone.is_empty() {
            struct_ser.serialize_field("timeZone", &self.time_zone)?;
        }
        if let Some(v) = self.what.as_ref() {
            match v {
                event::What::Answer(v) => {
                    struct_ser.serialize_field("answer", v)?;
                }
                event::What::Question(v) => {
                    struct_ser.serialize_field("question", v)?;
                }
                event::What::Prediction(v) => {
                    struct_ser.serialize_field("prediction", v)?;
                }
                event::What::Explanation(v) => {
                    struct_ser.serialize_field("explanation", v)?;
                }
                event::What::Help(v) => {
                    struct_ser.serialize_field("help", v)?;
                }
                event::What::Exercise(v) => {
                    struct_ser.serialize_field("exercise", v)?;
                }
                event::What::Declared(v) => {
                    struct_ser.serialize_field("declared", v)?;
                }
                event::What::Correction(v) => {
                    struct_ser.serialize_field("correction", v)?;
                }
                event::What::Nudge(v) => {
                    struct_ser.serialize_field("nudge", v)?;
                }
                event::What::Refresher(v) => {
                    struct_ser.serialize_field("refresher", v)?;
                }
                event::What::PageEdit(v) => {
                    struct_ser.serialize_field("pageEdit", v)?;
                }
                event::What::NoteTaken(v) => {
                    struct_ser.serialize_field("noteTaken", v)?;
                }
                event::What::Told(v) => {
                    struct_ser.serialize_field("told", v)?;
                }
            }
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Event {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "event_id",
            "eventId",
            "at",
            "source",
            "context",
            "topic_ids",
            "topicIds",
            "utc_offset_minutes",
            "utcOffsetMinutes",
            "time_zone",
            "timeZone",
            "answer",
            "question",
            "prediction",
            "explanation",
            "help",
            "exercise",
            "declared",
            "correction",
            "nudge",
            "refresher",
            "page_edit",
            "pageEdit",
            "note_taken",
            "noteTaken",
            "told",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EventId,
            At,
            Source,
            Context,
            TopicIds,
            UtcOffsetMinutes,
            TimeZone,
            Answer,
            Question,
            Prediction,
            Explanation,
            Help,
            Exercise,
            Declared,
            Correction,
            Nudge,
            Refresher,
            PageEdit,
            NoteTaken,
            Told,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "eventId" | "event_id" => Ok(GeneratedField::EventId),
                            "at" => Ok(GeneratedField::At),
                            "source" => Ok(GeneratedField::Source),
                            "context" => Ok(GeneratedField::Context),
                            "topicIds" | "topic_ids" => Ok(GeneratedField::TopicIds),
                            "utcOffsetMinutes" | "utc_offset_minutes" => Ok(GeneratedField::UtcOffsetMinutes),
                            "timeZone" | "time_zone" => Ok(GeneratedField::TimeZone),
                            "answer" => Ok(GeneratedField::Answer),
                            "question" => Ok(GeneratedField::Question),
                            "prediction" => Ok(GeneratedField::Prediction),
                            "explanation" => Ok(GeneratedField::Explanation),
                            "help" => Ok(GeneratedField::Help),
                            "exercise" => Ok(GeneratedField::Exercise),
                            "declared" => Ok(GeneratedField::Declared),
                            "correction" => Ok(GeneratedField::Correction),
                            "nudge" => Ok(GeneratedField::Nudge),
                            "refresher" => Ok(GeneratedField::Refresher),
                            "pageEdit" | "page_edit" => Ok(GeneratedField::PageEdit),
                            "noteTaken" | "note_taken" => Ok(GeneratedField::NoteTaken),
                            "told" => Ok(GeneratedField::Told),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Event;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Event")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Event, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut event_id__ = None;
                let mut at__ = None;
                let mut source__ = None;
                let mut context__ = None;
                let mut topic_ids__ = None;
                let mut utc_offset_minutes__ = None;
                let mut time_zone__ = None;
                let mut what__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EventId => {
                            if event_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("eventId"));
                            }
                            event_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::At => {
                            if at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("at"));
                            }
                            at__ = map_.next_value()?;
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = map_.next_value()?;
                        }
                        GeneratedField::Context => {
                            if context__.is_some() {
                                return Err(serde::de::Error::duplicate_field("context"));
                            }
                            context__ = map_.next_value()?;
                        }
                        GeneratedField::TopicIds => {
                            if topic_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("topicIds"));
                            }
                            topic_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UtcOffsetMinutes => {
                            if utc_offset_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("utcOffsetMinutes"));
                            }
                            utc_offset_minutes__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::TimeZone => {
                            if time_zone__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timeZone"));
                            }
                            time_zone__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Answer => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("answer"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Answer)
;
                        }
                        GeneratedField::Question => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("question"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Question)
;
                        }
                        GeneratedField::Prediction => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prediction"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Prediction)
;
                        }
                        GeneratedField::Explanation => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("explanation"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Explanation)
;
                        }
                        GeneratedField::Help => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("help"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Help)
;
                        }
                        GeneratedField::Exercise => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exercise"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Exercise)
;
                        }
                        GeneratedField::Declared => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("declared"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Declared)
;
                        }
                        GeneratedField::Correction => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("correction"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Correction)
;
                        }
                        GeneratedField::Nudge => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nudge"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Nudge)
;
                        }
                        GeneratedField::Refresher => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("refresher"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Refresher)
;
                        }
                        GeneratedField::PageEdit => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageEdit"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::PageEdit)
;
                        }
                        GeneratedField::NoteTaken => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("noteTaken"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::NoteTaken)
;
                        }
                        GeneratedField::Told => {
                            if what__.is_some() {
                                return Err(serde::de::Error::duplicate_field("told"));
                            }
                            what__ = map_.next_value::<::std::option::Option<_>>()?.map(event::What::Told)
;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Event {
                    event_id: event_id__.unwrap_or_default(),
                    at: at__,
                    source: source__,
                    context: context__,
                    topic_ids: topic_ids__.unwrap_or_default(),
                    utc_offset_minutes: utc_offset_minutes__,
                    time_zone: time_zone__.unwrap_or_default(),
                    what: what__,
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Event", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Exercise {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.exercise_id.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Exercise", len)?;
        if !self.exercise_id.is_empty() {
            struct_ser.serialize_field("exerciseId", &self.exercise_id)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Exercise {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "exercise_id",
            "exerciseId",
            "status",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ExerciseId,
            Status,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "exerciseId" | "exercise_id" => Ok(GeneratedField::ExerciseId),
                            "status" => Ok(GeneratedField::Status),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Exercise;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Exercise")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Exercise, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut exercise_id__ = None;
                let mut status__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ExerciseId => {
                            if exercise_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exerciseId"));
                            }
                            exercise_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Exercise {
                    exercise_id: exercise_id__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Exercise", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Explanation {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.text.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Explanation", len)?;
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Explanation {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "text",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Text,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "text" => Ok(GeneratedField::Text),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Explanation;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Explanation")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Explanation, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut text__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Explanation {
                    text: text__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Explanation", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Fading {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.stability_days != 0. {
            len += 1;
        }
        if self.expected_by.is_some() {
            len += 1;
        }
        if self.pace != 0. {
            len += 1;
        }
        if self.recalls != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Fading", len)?;
        if self.stability_days != 0. {
            struct_ser.serialize_field("stabilityDays", &self.stability_days)?;
        }
        if let Some(v) = self.expected_by.as_ref() {
            struct_ser.serialize_field("expectedBy", v)?;
        }
        if self.pace != 0. {
            struct_ser.serialize_field("pace", &self.pace)?;
        }
        if self.recalls != 0 {
            struct_ser.serialize_field("recalls", &self.recalls)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Fading {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "stability_days",
            "stabilityDays",
            "expected_by",
            "expectedBy",
            "pace",
            "recalls",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            StabilityDays,
            ExpectedBy,
            Pace,
            Recalls,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "stabilityDays" | "stability_days" => Ok(GeneratedField::StabilityDays),
                            "expectedBy" | "expected_by" => Ok(GeneratedField::ExpectedBy),
                            "pace" => Ok(GeneratedField::Pace),
                            "recalls" => Ok(GeneratedField::Recalls),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Fading;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Fading")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Fading, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut stability_days__ = None;
                let mut expected_by__ = None;
                let mut pace__ = None;
                let mut recalls__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::StabilityDays => {
                            if stability_days__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stabilityDays"));
                            }
                            stability_days__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ExpectedBy => {
                            if expected_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedBy"));
                            }
                            expected_by__ = map_.next_value()?;
                        }
                        GeneratedField::Pace => {
                            if pace__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pace"));
                            }
                            pace__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Recalls => {
                            if recalls__.is_some() {
                                return Err(serde::de::Error::duplicate_field("recalls"));
                            }
                            recalls__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Fading {
                    stability_days: stability_days__.unwrap_or_default(),
                    expected_by: expected_by__,
                    pace: pace__.unwrap_or_default(),
                    recalls: recalls__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Fading", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Fluency {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "FLUENCY_UNSPECIFIED",
            Self::New => "FLUENCY_NEW",
            Self::Some => "FLUENCY_SOME",
            Self::Working => "FLUENCY_WORKING",
            Self::Fluent => "FLUENCY_FLUENT",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for Fluency {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "FLUENCY_UNSPECIFIED",
            "FLUENCY_NEW",
            "FLUENCY_SOME",
            "FLUENCY_WORKING",
            "FLUENCY_FLUENT",
        ];

        struct GeneratedVisitor;

        impl serde::de::Visitor<'_> for GeneratedVisitor {
            type Value = Fluency;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "FLUENCY_UNSPECIFIED" => Ok(Fluency::Unspecified),
                    "FLUENCY_NEW" => Ok(Fluency::New),
                    "FLUENCY_SOME" => Ok(Fluency::Some),
                    "FLUENCY_WORKING" => Ok(Fluency::Working),
                    "FLUENCY_FLUENT" => Ok(Fluency::Fluent),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for HelpUsed {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.kind.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.HelpUsed", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HelpUsed {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "kind" => Ok(GeneratedField::Kind),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HelpUsed;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.HelpUsed")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HelpUsed, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HelpUsed {
                    kind: kind__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.HelpUsed", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Ink {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.strokes.is_empty() {
            len += 1;
        }
        if self.width != 0. {
            len += 1;
        }
        if self.height != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Ink", len)?;
        if !self.strokes.is_empty() {
            struct_ser.serialize_field("strokes", &self.strokes)?;
        }
        if self.width != 0. {
            struct_ser.serialize_field("width", &self.width)?;
        }
        if self.height != 0. {
            struct_ser.serialize_field("height", &self.height)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Ink {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "strokes",
            "width",
            "height",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Strokes,
            Width,
            Height,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "strokes" => Ok(GeneratedField::Strokes),
                            "width" => Ok(GeneratedField::Width),
                            "height" => Ok(GeneratedField::Height),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Ink;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Ink")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Ink, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut strokes__ = None;
                let mut width__ = None;
                let mut height__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Strokes => {
                            if strokes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("strokes"));
                            }
                            strokes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Width => {
                            if width__.is_some() {
                                return Err(serde::de::Error::duplicate_field("width"));
                            }
                            width__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Height => {
                            if height__.is_some() {
                                return Err(serde::de::Error::duplicate_field("height"));
                            }
                            height__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Ink {
                    strokes: strokes__.unwrap_or_default(),
                    width: width__.unwrap_or_default(),
                    height: height__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Ink", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NoteTaken {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.note_id.is_empty() {
            len += 1;
        }
        if !self.anchor_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.NoteTaken", len)?;
        if !self.note_id.is_empty() {
            struct_ser.serialize_field("noteId", &self.note_id)?;
        }
        if !self.anchor_id.is_empty() {
            struct_ser.serialize_field("anchorId", &self.anchor_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NoteTaken {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "note_id",
            "noteId",
            "anchor_id",
            "anchorId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            NoteId,
            AnchorId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "noteId" | "note_id" => Ok(GeneratedField::NoteId),
                            "anchorId" | "anchor_id" => Ok(GeneratedField::AnchorId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NoteTaken;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.NoteTaken")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NoteTaken, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut note_id__ = None;
                let mut anchor_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::NoteId => {
                            if note_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("noteId"));
                            }
                            note_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AnchorId => {
                            if anchor_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("anchorId"));
                            }
                            anchor_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(NoteTaken {
                    note_id: note_id__.unwrap_or_default(),
                    anchor_id: anchor_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.NoteTaken", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Nudge {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.kind != 0 {
            len += 1;
        }
        if !self.text.is_empty() {
            len += 1;
        }
        if self.response != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Nudge", len)?;
        if self.kind != 0 {
            let v = NudgeKind::try_from(self.kind)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.kind)))?;
            struct_ser.serialize_field("kind", &v)?;
        }
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        if self.response != 0 {
            let v = NudgeResponse::try_from(self.response)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.response)))?;
            struct_ser.serialize_field("response", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Nudge {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "text",
            "response",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Text,
            Response,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "kind" => Ok(GeneratedField::Kind),
                            "text" => Ok(GeneratedField::Text),
                            "response" => Ok(GeneratedField::Response),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Nudge;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Nudge")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Nudge, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut text__ = None;
                let mut response__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value::<NudgeKind>()? as i32);
                        }
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Response => {
                            if response__.is_some() {
                                return Err(serde::de::Error::duplicate_field("response"));
                            }
                            response__ = Some(map_.next_value::<NudgeResponse>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Nudge {
                    kind: kind__.unwrap_or_default(),
                    text: text__.unwrap_or_default(),
                    response: response__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Nudge", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NudgeKind {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "NUDGE_KIND_UNSPECIFIED",
            Self::Default => "NUDGE_KIND_DEFAULT",
            Self::Feedback => "NUDGE_KIND_FEEDBACK",
            Self::CheckCertainty => "NUDGE_KIND_CHECK_CERTAINTY",
            Self::Plan => "NUDGE_KIND_PLAN",
            Self::FewerChoices => "NUDGE_KIND_FEWER_CHOICES",
            Self::WhatItBuys => "NUDGE_KIND_WHAT_IT_BUYS",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for NudgeKind {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "NUDGE_KIND_UNSPECIFIED",
            "NUDGE_KIND_DEFAULT",
            "NUDGE_KIND_FEEDBACK",
            "NUDGE_KIND_CHECK_CERTAINTY",
            "NUDGE_KIND_PLAN",
            "NUDGE_KIND_FEWER_CHOICES",
            "NUDGE_KIND_WHAT_IT_BUYS",
        ];

        struct GeneratedVisitor;

        impl serde::de::Visitor<'_> for GeneratedVisitor {
            type Value = NudgeKind;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "NUDGE_KIND_UNSPECIFIED" => Ok(NudgeKind::Unspecified),
                    "NUDGE_KIND_DEFAULT" => Ok(NudgeKind::Default),
                    "NUDGE_KIND_FEEDBACK" => Ok(NudgeKind::Feedback),
                    "NUDGE_KIND_CHECK_CERTAINTY" => Ok(NudgeKind::CheckCertainty),
                    "NUDGE_KIND_PLAN" => Ok(NudgeKind::Plan),
                    "NUDGE_KIND_FEWER_CHOICES" => Ok(NudgeKind::FewerChoices),
                    "NUDGE_KIND_WHAT_IT_BUYS" => Ok(NudgeKind::WhatItBuys),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for NudgeResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "NUDGE_RESPONSE_UNSPECIFIED",
            Self::Taken => "NUDGE_RESPONSE_TAKEN",
            Self::Declined => "NUDGE_RESPONSE_DECLINED",
            Self::Ignored => "NUDGE_RESPONSE_IGNORED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for NudgeResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "NUDGE_RESPONSE_UNSPECIFIED",
            "NUDGE_RESPONSE_TAKEN",
            "NUDGE_RESPONSE_DECLINED",
            "NUDGE_RESPONSE_IGNORED",
        ];

        struct GeneratedVisitor;

        impl serde::de::Visitor<'_> for GeneratedVisitor {
            type Value = NudgeResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "NUDGE_RESPONSE_UNSPECIFIED" => Ok(NudgeResponse::Unspecified),
                    "NUDGE_RESPONSE_TAKEN" => Ok(NudgeResponse::Taken),
                    "NUDGE_RESPONSE_DECLINED" => Ok(NudgeResponse::Declined),
                    "NUDGE_RESPONSE_IGNORED" => Ok(NudgeResponse::Ignored),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for PageEdit {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.page_id.is_empty() {
            len += 1;
        }
        if !self.old_text.is_empty() {
            len += 1;
        }
        if !self.new_text.is_empty() {
            len += 1;
        }
        if !self.evidence.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.PageEdit", len)?;
        if !self.page_id.is_empty() {
            struct_ser.serialize_field("pageId", &self.page_id)?;
        }
        if !self.old_text.is_empty() {
            struct_ser.serialize_field("oldText", &self.old_text)?;
        }
        if !self.new_text.is_empty() {
            struct_ser.serialize_field("newText", &self.new_text)?;
        }
        if !self.evidence.is_empty() {
            struct_ser.serialize_field("evidence", &self.evidence)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PageEdit {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "page_id",
            "pageId",
            "old_text",
            "oldText",
            "new_text",
            "newText",
            "evidence",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            PageId,
            OldText,
            NewText,
            Evidence,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "pageId" | "page_id" => Ok(GeneratedField::PageId),
                            "oldText" | "old_text" => Ok(GeneratedField::OldText),
                            "newText" | "new_text" => Ok(GeneratedField::NewText),
                            "evidence" => Ok(GeneratedField::Evidence),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PageEdit;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.PageEdit")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PageEdit, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut page_id__ = None;
                let mut old_text__ = None;
                let mut new_text__ = None;
                let mut evidence__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::PageId => {
                            if page_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageId"));
                            }
                            page_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OldText => {
                            if old_text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("oldText"));
                            }
                            old_text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NewText => {
                            if new_text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("newText"));
                            }
                            new_text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Evidence => {
                            if evidence__.is_some() {
                                return Err(serde::de::Error::duplicate_field("evidence"));
                            }
                            evidence__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PageEdit {
                    page_id: page_id__.unwrap_or_default(),
                    old_text: old_text__.unwrap_or_default(),
                    new_text: new_text__.unwrap_or_default(),
                    evidence: evidence__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.PageEdit", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Prediction {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.text.is_empty() {
            len += 1;
        }
        if self.confidence != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Prediction", len)?;
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        if self.confidence != 0 {
            let v = Confidence::try_from(self.confidence)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.confidence)))?;
            struct_ser.serialize_field("confidence", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Prediction {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "text",
            "confidence",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Text,
            Confidence,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "text" => Ok(GeneratedField::Text),
                            "confidence" => Ok(GeneratedField::Confidence),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Prediction;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Prediction")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Prediction, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut text__ = None;
                let mut confidence__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Confidence => {
                            if confidence__.is_some() {
                                return Err(serde::de::Error::duplicate_field("confidence"));
                            }
                            confidence__ = Some(map_.next_value::<Confidence>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Prediction {
                    text: text__.unwrap_or_default(),
                    confidence: confidence__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Prediction", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Question {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.text.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Question", len)?;
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Question {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "text",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Text,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "text" => Ok(GeneratedField::Text),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Question;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Question")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Question, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut text__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Question {
                    text: text__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Question", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Reason {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.text.is_empty() {
            len += 1;
        }
        if !self.event_ids.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Reason", len)?;
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        if !self.event_ids.is_empty() {
            struct_ser.serialize_field("eventIds", &self.event_ids)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Reason {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "text",
            "event_ids",
            "eventIds",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Text,
            EventIds,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "text" => Ok(GeneratedField::Text),
                            "eventIds" | "event_ids" => Ok(GeneratedField::EventIds),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Reason;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Reason")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Reason, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut text__ = None;
                let mut event_ids__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EventIds => {
                            if event_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("eventIds"));
                            }
                            event_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Reason {
                    text: text__.unwrap_or_default(),
                    event_ids: event_ids__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Reason", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Refresher {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.refresher_id.is_empty() {
            len += 1;
        }
        if !self.topic_id.is_empty() {
            len += 1;
        }
        if self.reason != 0 {
            len += 1;
        }
        if !self.note.is_empty() {
            len += 1;
        }
        if self.minutes != 0 {
            len += 1;
        }
        if self.due.is_some() {
            len += 1;
        }
        if self.status != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Refresher", len)?;
        if !self.refresher_id.is_empty() {
            struct_ser.serialize_field("refresherId", &self.refresher_id)?;
        }
        if !self.topic_id.is_empty() {
            struct_ser.serialize_field("topicId", &self.topic_id)?;
        }
        if self.reason != 0 {
            let v = RefresherReason::try_from(self.reason)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.reason)))?;
            struct_ser.serialize_field("reason", &v)?;
        }
        if !self.note.is_empty() {
            struct_ser.serialize_field("note", &self.note)?;
        }
        if self.minutes != 0 {
            struct_ser.serialize_field("minutes", &self.minutes)?;
        }
        if let Some(v) = self.due.as_ref() {
            struct_ser.serialize_field("due", v)?;
        }
        if self.status != 0 {
            let v = RefresherStatus::try_from(self.status)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.status)))?;
            struct_ser.serialize_field("status", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Refresher {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "refresher_id",
            "refresherId",
            "topic_id",
            "topicId",
            "reason",
            "note",
            "minutes",
            "due",
            "status",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            RefresherId,
            TopicId,
            Reason,
            Note,
            Minutes,
            Due,
            Status,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "refresherId" | "refresher_id" => Ok(GeneratedField::RefresherId),
                            "topicId" | "topic_id" => Ok(GeneratedField::TopicId),
                            "reason" => Ok(GeneratedField::Reason),
                            "note" => Ok(GeneratedField::Note),
                            "minutes" => Ok(GeneratedField::Minutes),
                            "due" => Ok(GeneratedField::Due),
                            "status" => Ok(GeneratedField::Status),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Refresher;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Refresher")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Refresher, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut refresher_id__ = None;
                let mut topic_id__ = None;
                let mut reason__ = None;
                let mut note__ = None;
                let mut minutes__ = None;
                let mut due__ = None;
                let mut status__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::RefresherId => {
                            if refresher_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("refresherId"));
                            }
                            refresher_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TopicId => {
                            if topic_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("topicId"));
                            }
                            topic_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value::<RefresherReason>()? as i32);
                        }
                        GeneratedField::Note => {
                            if note__.is_some() {
                                return Err(serde::de::Error::duplicate_field("note"));
                            }
                            note__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Minutes => {
                            if minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("minutes"));
                            }
                            minutes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Due => {
                            if due__.is_some() {
                                return Err(serde::de::Error::duplicate_field("due"));
                            }
                            due__ = map_.next_value()?;
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value::<RefresherStatus>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Refresher {
                    refresher_id: refresher_id__.unwrap_or_default(),
                    topic_id: topic_id__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    note: note__.unwrap_or_default(),
                    minutes: minutes__.unwrap_or_default(),
                    due: due__,
                    status: status__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Refresher", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RefresherReason {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "REFRESHER_REASON_UNSPECIFIED",
            Self::Faded => "REFRESHER_REASON_FADED",
            Self::Lost => "REFRESHER_REASON_LOST",
            Self::NeverSettled => "REFRESHER_REASON_NEVER_SETTLED",
            Self::Weak => "REFRESHER_REASON_WEAK",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for RefresherReason {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "REFRESHER_REASON_UNSPECIFIED",
            "REFRESHER_REASON_FADED",
            "REFRESHER_REASON_LOST",
            "REFRESHER_REASON_NEVER_SETTLED",
            "REFRESHER_REASON_WEAK",
        ];

        struct GeneratedVisitor;

        impl serde::de::Visitor<'_> for GeneratedVisitor {
            type Value = RefresherReason;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "REFRESHER_REASON_UNSPECIFIED" => Ok(RefresherReason::Unspecified),
                    "REFRESHER_REASON_FADED" => Ok(RefresherReason::Faded),
                    "REFRESHER_REASON_LOST" => Ok(RefresherReason::Lost),
                    "REFRESHER_REASON_NEVER_SETTLED" => Ok(RefresherReason::NeverSettled),
                    "REFRESHER_REASON_WEAK" => Ok(RefresherReason::Weak),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for RefresherStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "REFRESHER_STATUS_UNSPECIFIED",
            Self::Planned => "REFRESHER_STATUS_PLANNED",
            Self::Done => "REFRESHER_STATUS_DONE",
            Self::Snoozed => "REFRESHER_STATUS_SNOOZED",
            Self::Dismissed => "REFRESHER_STATUS_DISMISSED",
            Self::Offered => "REFRESHER_STATUS_OFFERED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for RefresherStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "REFRESHER_STATUS_UNSPECIFIED",
            "REFRESHER_STATUS_PLANNED",
            "REFRESHER_STATUS_DONE",
            "REFRESHER_STATUS_SNOOZED",
            "REFRESHER_STATUS_DISMISSED",
            "REFRESHER_STATUS_OFFERED",
        ];

        struct GeneratedVisitor;

        impl serde::de::Visitor<'_> for GeneratedVisitor {
            type Value = RefresherStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "REFRESHER_STATUS_UNSPECIFIED" => Ok(RefresherStatus::Unspecified),
                    "REFRESHER_STATUS_PLANNED" => Ok(RefresherStatus::Planned),
                    "REFRESHER_STATUS_DONE" => Ok(RefresherStatus::Done),
                    "REFRESHER_STATUS_SNOOZED" => Ok(RefresherStatus::Snoozed),
                    "REFRESHER_STATUS_DISMISSED" => Ok(RefresherStatus::Dismissed),
                    "REFRESHER_STATUS_OFFERED" => Ok(RefresherStatus::Offered),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for Source {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.device_id.is_empty() {
            len += 1;
        }
        if !self.client.is_empty() {
            len += 1;
        }
        if !self.client_version.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Source", len)?;
        if !self.device_id.is_empty() {
            struct_ser.serialize_field("deviceId", &self.device_id)?;
        }
        if !self.client.is_empty() {
            struct_ser.serialize_field("client", &self.client)?;
        }
        if !self.client_version.is_empty() {
            struct_ser.serialize_field("clientVersion", &self.client_version)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Source {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "device_id",
            "deviceId",
            "client",
            "client_version",
            "clientVersion",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            DeviceId,
            Client,
            ClientVersion,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "deviceId" | "device_id" => Ok(GeneratedField::DeviceId),
                            "client" => Ok(GeneratedField::Client),
                            "clientVersion" | "client_version" => Ok(GeneratedField::ClientVersion),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Source;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Source")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Source, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut device_id__ = None;
                let mut client__ = None;
                let mut client_version__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::DeviceId => {
                            if device_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deviceId"));
                            }
                            device_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Client => {
                            if client__.is_some() {
                                return Err(serde::de::Error::duplicate_field("client"));
                            }
                            client__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ClientVersion => {
                            if client_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("clientVersion"));
                            }
                            client_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Source {
                    device_id: device_id__.unwrap_or_default(),
                    client: client__.unwrap_or_default(),
                    client_version: client_version__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Source", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Stroke {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.color != 0 {
            len += 1;
        }
        if self.width != 0. {
            len += 1;
        }
        if !self.xy.is_empty() {
            len += 1;
        }
        if !self.pressure.is_empty() {
            len += 1;
        }
        if !self.millis.is_empty() {
            len += 1;
        }
        if self.tool != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Stroke", len)?;
        if self.color != 0 {
            struct_ser.serialize_field("color", &self.color)?;
        }
        if self.width != 0. {
            struct_ser.serialize_field("width", &self.width)?;
        }
        if !self.xy.is_empty() {
            struct_ser.serialize_field("xy", &self.xy)?;
        }
        if !self.pressure.is_empty() {
            struct_ser.serialize_field("pressure", &self.pressure)?;
        }
        if !self.millis.is_empty() {
            struct_ser.serialize_field("millis", &self.millis)?;
        }
        if self.tool != 0 {
            let v = Tool::try_from(self.tool)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.tool)))?;
            struct_ser.serialize_field("tool", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Stroke {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "color",
            "width",
            "xy",
            "pressure",
            "millis",
            "tool",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Color,
            Width,
            Xy,
            Pressure,
            Millis,
            Tool,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "color" => Ok(GeneratedField::Color),
                            "width" => Ok(GeneratedField::Width),
                            "xy" => Ok(GeneratedField::Xy),
                            "pressure" => Ok(GeneratedField::Pressure),
                            "millis" => Ok(GeneratedField::Millis),
                            "tool" => Ok(GeneratedField::Tool),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Stroke;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Stroke")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Stroke, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut color__ = None;
                let mut width__ = None;
                let mut xy__ = None;
                let mut pressure__ = None;
                let mut millis__ = None;
                let mut tool__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Color => {
                            if color__.is_some() {
                                return Err(serde::de::Error::duplicate_field("color"));
                            }
                            color__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Width => {
                            if width__.is_some() {
                                return Err(serde::de::Error::duplicate_field("width"));
                            }
                            width__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Xy => {
                            if xy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("xy"));
                            }
                            xy__ = 
                                Some(map_.next_value::<Vec<::pbjson::private::NumberDeserialize<_>>>()?
                                    .into_iter().map(|x| x.0).collect())
                            ;
                        }
                        GeneratedField::Pressure => {
                            if pressure__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pressure"));
                            }
                            pressure__ = 
                                Some(map_.next_value::<Vec<::pbjson::private::NumberDeserialize<_>>>()?
                                    .into_iter().map(|x| x.0).collect())
                            ;
                        }
                        GeneratedField::Millis => {
                            if millis__.is_some() {
                                return Err(serde::de::Error::duplicate_field("millis"));
                            }
                            millis__ = 
                                Some(map_.next_value::<Vec<::pbjson::private::NumberDeserialize<_>>>()?
                                    .into_iter().map(|x| x.0).collect())
                            ;
                        }
                        GeneratedField::Tool => {
                            if tool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tool"));
                            }
                            tool__ = Some(map_.next_value::<Tool>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Stroke {
                    color: color__.unwrap_or_default(),
                    width: width__.unwrap_or_default(),
                    xy: xy__.unwrap_or_default(),
                    pressure: pressure__.unwrap_or_default(),
                    millis: millis__.unwrap_or_default(),
                    tool: tool__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Stroke", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Told {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.line_id.is_empty() {
            len += 1;
        }
        if !self.area_id.is_empty() {
            len += 1;
        }
        if !self.choice.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Told", len)?;
        if !self.line_id.is_empty() {
            struct_ser.serialize_field("lineId", &self.line_id)?;
        }
        if !self.area_id.is_empty() {
            struct_ser.serialize_field("areaId", &self.area_id)?;
        }
        if !self.choice.is_empty() {
            struct_ser.serialize_field("choice", &self.choice)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Told {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "line_id",
            "lineId",
            "area_id",
            "areaId",
            "choice",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            LineId,
            AreaId,
            Choice,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "lineId" | "line_id" => Ok(GeneratedField::LineId),
                            "areaId" | "area_id" => Ok(GeneratedField::AreaId),
                            "choice" => Ok(GeneratedField::Choice),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Told;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Told")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Told, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut line_id__ = None;
                let mut area_id__ = None;
                let mut choice__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::LineId => {
                            if line_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lineId"));
                            }
                            line_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AreaId => {
                            if area_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("areaId"));
                            }
                            area_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Choice => {
                            if choice__.is_some() {
                                return Err(serde::de::Error::duplicate_field("choice"));
                            }
                            choice__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Told {
                    line_id: line_id__.unwrap_or_default(),
                    area_id: area_id__.unwrap_or_default(),
                    choice: choice__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Told", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Tool {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "TOOL_UNSPECIFIED",
            Self::Pen => "TOOL_PEN",
            Self::Pencil => "TOOL_PENCIL",
            Self::Highlighter => "TOOL_HIGHLIGHTER",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for Tool {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "TOOL_UNSPECIFIED",
            "TOOL_PEN",
            "TOOL_PENCIL",
            "TOOL_HIGHLIGHTER",
        ];

        struct GeneratedVisitor;

        impl serde::de::Visitor<'_> for GeneratedVisitor {
            type Value = Tool;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "TOOL_UNSPECIFIED" => Ok(Tool::Unspecified),
                    "TOOL_PEN" => Ok(Tool::Pen),
                    "TOOL_PENCIL" => Ok(Tool::Pencil),
                    "TOOL_HIGHLIGHTER" => Ok(Tool::Highlighter),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for Topic {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.topic_id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.area_id.is_empty() {
            len += 1;
        }
        if !self.concepts.is_empty() {
            len += 1;
        }
        if !self.prerequisites.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("learning_studio.v1.Topic", len)?;
        if !self.topic_id.is_empty() {
            struct_ser.serialize_field("topicId", &self.topic_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.area_id.is_empty() {
            struct_ser.serialize_field("areaId", &self.area_id)?;
        }
        if !self.concepts.is_empty() {
            struct_ser.serialize_field("concepts", &self.concepts)?;
        }
        if !self.prerequisites.is_empty() {
            struct_ser.serialize_field("prerequisites", &self.prerequisites)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Topic {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "topic_id",
            "topicId",
            "name",
            "area_id",
            "areaId",
            "concepts",
            "prerequisites",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            TopicId,
            Name,
            AreaId,
            Concepts,
            Prerequisites,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl serde::de::Visitor<'_> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "topicId" | "topic_id" => Ok(GeneratedField::TopicId),
                            "name" => Ok(GeneratedField::Name),
                            "areaId" | "area_id" => Ok(GeneratedField::AreaId),
                            "concepts" => Ok(GeneratedField::Concepts),
                            "prerequisites" => Ok(GeneratedField::Prerequisites),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Topic;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct learning_studio.v1.Topic")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Topic, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut topic_id__ = None;
                let mut name__ = None;
                let mut area_id__ = None;
                let mut concepts__ = None;
                let mut prerequisites__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::TopicId => {
                            if topic_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("topicId"));
                            }
                            topic_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AreaId => {
                            if area_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("areaId"));
                            }
                            area_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Concepts => {
                            if concepts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("concepts"));
                            }
                            concepts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Prerequisites => {
                            if prerequisites__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prerequisites"));
                            }
                            prerequisites__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Topic {
                    topic_id: topic_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    area_id: area_id__.unwrap_or_default(),
                    concepts: concepts__.unwrap_or_default(),
                    prerequisites: prerequisites__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("learning_studio.v1.Topic", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TopicState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "TOPIC_STATE_UNSPECIFIED",
            Self::Developing => "TOPIC_STATE_DEVELOPING",
            Self::Strong => "TOPIC_STATE_STRONG",
            Self::Shaky => "TOPIC_STATE_SHAKY",
            Self::Fading => "TOPIC_STATE_FADING",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for TopicState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "TOPIC_STATE_UNSPECIFIED",
            "TOPIC_STATE_DEVELOPING",
            "TOPIC_STATE_STRONG",
            "TOPIC_STATE_SHAKY",
            "TOPIC_STATE_FADING",
        ];

        struct GeneratedVisitor;

        impl serde::de::Visitor<'_> for GeneratedVisitor {
            type Value = TopicState;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "TOPIC_STATE_UNSPECIFIED" => Ok(TopicState::Unspecified),
                    "TOPIC_STATE_DEVELOPING" => Ok(TopicState::Developing),
                    "TOPIC_STATE_STRONG" => Ok(TopicState::Strong),
                    "TOPIC_STATE_SHAKY" => Ok(TopicState::Shaky),
                    "TOPIC_STATE_FADING" => Ok(TopicState::Fading),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
