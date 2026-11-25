//! What the descriptor of a bench driver declares that the bench setup wizard picks from
//! (package FX-WIZ2, FR judgment 96 on the FX-WIZ request 2): its channels and its identity
//! fields. `hbs_bench` reads them with the descriptor; the registry supply only carries them
//! beside the driver's fields. No meaning is made of a name.

use std::ops::Range;
use std::sync::Arc;

use hbs_bench::descriptor::{Descriptor, IdentifyDecl};
use hbs_bench::template::TemplatePart;
use hbs_schema::Name;

/// The channels and the identity fields one descriptor declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Declared {
    /// `channels = { first, count }` as the numbers `first .. first + count`; `None` when the
    /// descriptor declares no channels (`hbs_bench.md` 32.2: absent, no count is filled in).
    pub(super) channels: Option<Range<u32>>,
    /// The names the `identify` reply captures, in the reply's order, each once (a name the
    /// reply repeats is one value, `hbs_bench.md` 32.3); `None` for `identify = "none"`.
    pub(super) identity: Option<Arc<[Name]>>,
}

impl Declared {
    pub(super) fn of(descriptor: &Descriptor) -> Declared {
        Declared {
            // A decoded descriptor's range fits (`Channels::numbers`, the decoder's own check).
            channels: descriptor.channels.as_ref().and_then(|c| c.numbers()),
            identity: match &descriptor.identify {
                IdentifyDecl::None { .. } => None,
                IdentifyDecl::Query(exchange) => {
                    let mut fields: Vec<Name> = Vec::new();
                    for part in &exchange.reply.parts {
                        if let TemplatePart::Placeholder { name, .. } = &part.value
                            && !fields.contains(name)
                        {
                            fields.push(name.clone());
                        }
                    }
                    Some(fields.into())
                }
            },
        }
    }
}
