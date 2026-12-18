//! Bounded, namespace-aware XML reading on top of `quick-xml`.
//!
//! Security rules enforced here, for every part the inspectors read:
//!
//! - A document type declaration (`<!DOCTYPE ...>`) is rejected. Without a DTD
//!   there are no entity declarations, so no entity expansion ("billion laughs")
//!   and no external entities (XXE) can happen. `quick-xml` never fetches
//!   anything; this module never resolves anything but the five predefined
//!   entities and numeric character references. Any other entity reference is
//!   an error.
//! - Element nesting depth and the number of events per part are limited.
//! - Input must be UTF-8 (with or without a byte order mark). OOXML and ODF
//!   parts are UTF-8 in practice; UTF-16 parts are reported as not inspected.

use std::ops::ControlFlow;

use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::reader::NsReader;

use crate::limits::Limits;

/// Why an XML part could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlError {
    /// The part declares a DTD (`<!DOCTYPE`), which is never processed.
    DocType,
    /// An entity other than the five predefined XML entities was referenced.
    UnknownEntity(String),
    /// Nesting deeper than [`Limits::max_xml_depth`].
    TooDeep(usize),
    /// More events than [`Limits::max_xml_events`].
    TooManyEvents(u64),
    /// Not valid UTF-8.
    NotUtf8,
    /// The XML is not well-formed.
    Malformed(String),
}

impl std::fmt::Display for XmlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            XmlError::DocType => write!(
                f,
                "the XML declares a document type (DTD); DTDs are never processed"
            ),
            XmlError::UnknownEntity(name) => {
                write!(f, "the XML references an undeclared entity `&{name};`")
            }
            XmlError::TooDeep(limit) => write!(f, "XML nesting is deeper than {limit} levels"),
            XmlError::TooManyEvents(limit) => {
                write!(
                    f,
                    "the XML part has more than {limit} elements and text nodes"
                )
            }
            XmlError::NotUtf8 => write!(f, "the XML part is not UTF-8 encoded"),
            XmlError::Malformed(detail) => write!(f, "the XML is not well-formed: {detail}"),
        }
    }
}

/// An element name resolved to its namespace URI and local name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    /// Namespace URI, or an empty string when the name is not in a namespace.
    pub ns: String,
    pub local: String,
}

impl Name {
    pub fn is(&self, ns: &str, local: &str) -> bool {
        self.ns == ns && self.local == local
    }
}

/// An attribute with its namespace URI (empty for unprefixed attributes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attr {
    pub ns: String,
    pub local: String,
    pub value: String,
}

/// A start tag with its attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: Name,
    pub attrs: Vec<Attr>,
}

impl Element {
    pub fn is(&self, ns: &str, local: &str) -> bool {
        self.name.is(ns, local)
    }

    /// Value of the attribute with the given namespace (empty for none) and local name.
    pub fn attr(&self, ns: &str, local: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|a| a.ns == ns && a.local == local)
            .map(|a| a.value.as_str())
    }
}

/// One step of the walk. Empty elements produce `Start` and `End`.
#[derive(Debug)]
pub enum XmlEvent<'a> {
    Start(&'a Element),
    End(&'a Element),
    Text(&'a str),
}

/// Walks a part and calls `visit` for every start tag, end tag and piece of
/// text, with the stack of open elements (the current element is the last one
/// for `Start` and `End`). The visitor can stop early with `ControlFlow::Break`.
pub fn walk<F>(bytes: &[u8], limits: &Limits, mut visit: F) -> Result<(), XmlError>
where
    F: FnMut(&[Element], XmlEvent<'_>) -> ControlFlow<()>,
{
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| XmlError::NotUtf8)?;
    let mut reader = NsReader::from_str(text);
    let config = reader.config_mut();
    config.expand_empty_elements = true;
    config.check_end_names = true;
    config.allow_unmatched_ends = false;
    config.trim_text(false);

    let mut stack: Vec<Element> = Vec::new();
    let mut events: u64 = 0;
    let mut pending_text = String::new();

    loop {
        events += 1;
        if events > limits.max_xml_events {
            return Err(XmlError::TooManyEvents(limits.max_xml_events));
        }
        let event = reader
            .read_resolved_event()
            .map(|(ns, ev)| (resolved_ns(&ns), ev));
        let (ns, event) = match event {
            Ok(v) => v,
            Err(e) => return Err(XmlError::Malformed(e.to_string())),
        };
        // Text arrives in pieces around entity references; deliver it in one piece.
        let is_text = matches!(
            event,
            Event::Text(_) | Event::CData(_) | Event::GeneralRef(_)
        );
        if !is_text && !pending_text.is_empty() {
            let flow = visit(&stack, XmlEvent::Text(&pending_text));
            pending_text.clear();
            if flow.is_break() {
                return Ok(());
            }
        }
        match event {
            Event::DocType(_) => return Err(XmlError::DocType),
            Event::Start(start) => {
                if stack.len() >= limits.max_xml_depth {
                    return Err(XmlError::TooDeep(limits.max_xml_depth));
                }
                let local = start.local_name().into_inner().to_owned();
                let mut attrs = Vec::new();
                for attr in start.attributes() {
                    let attr = attr.map_err(|e| XmlError::Malformed(e.to_string()))?;
                    let key = attr.key.as_ref();
                    if key == "xmlns" || key.starts_with("xmlns:") {
                        continue;
                    }
                    let (attr_ns, attr_local) = reader.resolver().resolve_attribute(attr.key);
                    let value = attr
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map_err(|e| match e {
                            quick_xml::Error::Escape(
                                quick_xml::escape::EscapeError::UnrecognizedEntity(_, name),
                            ) => XmlError::UnknownEntity(name),
                            other => XmlError::Malformed(other.to_string()),
                        })?;
                    attrs.push(Attr {
                        ns: resolved_ns(&attr_ns),
                        local: attr_local.into_inner().to_owned(),
                        value: value.into_owned(),
                    });
                }
                stack.push(Element {
                    name: Name { ns, local },
                    attrs,
                });
                if visit(&stack, XmlEvent::Start(stack.last().expect("just pushed"))).is_break() {
                    return Ok(());
                }
            }
            Event::End(_) => {
                let flow = match stack.last() {
                    Some(element) => visit(&stack, XmlEvent::End(element)),
                    None => return Err(XmlError::Malformed("unexpected end tag".into())),
                };
                stack.pop();
                if flow.is_break() {
                    return Ok(());
                }
            }
            Event::Text(t) => {
                if !stack.is_empty() {
                    pending_text.push_str(&t.xml10_content());
                }
            }
            Event::CData(c) => {
                if !stack.is_empty() {
                    pending_text.push_str(&c.into_inner());
                }
            }
            Event::GeneralRef(r) => match r.resolve_char_ref() {
                Ok(Some(ch)) => pending_text.push(ch),
                Ok(None) => {
                    let name = r.xml10_content();
                    match quick_xml::escape::resolve_predefined_entity(&name) {
                        Some(s) => pending_text.push_str(s),
                        None => return Err(XmlError::UnknownEntity(name.into_owned())),
                    }
                }
                Err(e) => return Err(XmlError::Malformed(e.to_string())),
            },
            Event::Eof => {
                if !stack.is_empty() {
                    return Err(XmlError::Malformed("unexpected end of document".into()));
                }
                return Ok(());
            }
            Event::Empty(_) | Event::Decl(_) | Event::PI(_) | Event::Comment(_) => {}
        }
    }
}

fn resolved_ns(ns: &ResolveResult<'_>) -> String {
    match ns {
        ResolveResult::Bound(ns) => ns.0.to_owned(),
        ResolveResult::Unbound | ResolveResult::Unknown(_) => String::new(),
    }
}

/// A direct child of the root element with its concatenated text and attributes.
#[derive(Debug, Clone)]
pub struct SimpleChild {
    pub element: Element,
    pub text: String,
}

/// Reads the direct children of the root element, with all text inside each child.
/// Used for flat property parts such as `docProps/core.xml` and `meta.xml`'s
/// `office:meta`.
pub fn children_of(
    bytes: &[u8],
    limits: &Limits,
    container_depth: usize,
) -> Result<Vec<SimpleChild>, XmlError> {
    let mut out: Vec<SimpleChild> = Vec::new();
    let mut current: Option<SimpleChild> = None;
    walk(bytes, limits, |stack, event| {
        match event {
            XmlEvent::Start(element) if stack.len() == container_depth + 1 => {
                current = Some(SimpleChild {
                    element: element.clone(),
                    text: String::new(),
                });
            }
            XmlEvent::Text(t) if stack.len() > container_depth => {
                if let Some(c) = current.as_mut() {
                    c.text.push_str(t);
                }
            }
            XmlEvent::End(_) if stack.len() == container_depth + 1 => {
                if let Some(c) = current.take() {
                    out.push(c);
                }
            }
            _ => {}
        }
        ControlFlow::Continue(())
    })?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(xml: &str) -> Result<Vec<String>, XmlError> {
        let mut out = Vec::new();
        walk(xml.as_bytes(), &Limits::default(), |_, ev| {
            match ev {
                XmlEvent::Start(e) => out.push(format!("<{}|{}>", e.name.ns, e.name.local)),
                XmlEvent::End(e) => out.push(format!("</{}>", e.name.local)),
                XmlEvent::Text(t) => out.push(t.to_owned()),
            }
            ControlFlow::Continue(())
        })?;
        Ok(out)
    }

    #[test]
    fn resolves_namespaces_by_uri_not_prefix() {
        let got = collect(r#"<x:a xmlns:x="urn:one"><y:b xmlns:y="urn:one"/></x:a>"#).unwrap();
        assert_eq!(got, ["<urn:one|a>", "<urn:one|b>", "</b>", "</a>"]);
    }

    #[test]
    fn predefined_and_numeric_references_are_resolved() {
        let got = collect("<a>x &amp; &lt;y&gt; &#65;&#x42;</a>").unwrap();
        assert_eq!(got, ["<|a>", "x & <y> AB", "</a>"]);
    }

    #[test]
    fn doctype_is_rejected() {
        let xml = r#"<?xml version="1.0"?><!DOCTYPE a [<!ENTITY e "boom">]><a>&e;</a>"#;
        assert_eq!(collect(xml), Err(XmlError::DocType));
    }

    #[test]
    fn external_entity_declaration_is_rejected() {
        let xml = r#"<!DOCTYPE a [<!ENTITY xxe SYSTEM "file:///etc/passwd">]><a>&xxe;</a>"#;
        assert_eq!(collect(xml), Err(XmlError::DocType));
    }

    #[test]
    fn undeclared_entity_is_an_error() {
        assert_eq!(
            collect("<a>&nope;</a>"),
            Err(XmlError::UnknownEntity("nope".into()))
        );
        assert!(matches!(
            collect(r#"<a b="&nope;"/>"#),
            Err(XmlError::UnknownEntity(_))
        ));
    }

    #[test]
    fn depth_is_limited() {
        let limits = Limits {
            max_xml_depth: 10,
            ..Limits::default()
        };
        let xml = format!("{}{}", "<a>".repeat(11), "</a>".repeat(11));
        let r = walk(xml.as_bytes(), &limits, |_, _| ControlFlow::Continue(()));
        assert_eq!(r, Err(XmlError::TooDeep(10)));
        let ok = format!("{}{}", "<a>".repeat(10), "</a>".repeat(10));
        assert!(walk(ok.as_bytes(), &limits, |_, _| ControlFlow::Continue(())).is_ok());
    }

    #[test]
    fn event_count_is_limited() {
        let limits = Limits {
            max_xml_events: 100,
            ..Limits::default()
        };
        let xml = format!("<r>{}</r>", "<a/>".repeat(100));
        let r = walk(xml.as_bytes(), &limits, |_, _| ControlFlow::Continue(()));
        assert_eq!(r, Err(XmlError::TooManyEvents(100)));
    }

    #[test]
    fn malformed_xml_is_an_error() {
        assert!(matches!(collect("<a><b></a>"), Err(XmlError::Malformed(_))));
        assert!(matches!(collect("<a>"), Err(XmlError::Malformed(_))));
        assert_eq!(
            walk(b"<a>\xff</a>", &Limits::default(), |_, _| {
                ControlFlow::Continue(())
            }),
            Err(XmlError::NotUtf8)
        );
    }

    #[test]
    fn byte_order_mark_is_accepted() {
        let r = walk(b"\xEF\xBB\xBF<a/>", &Limits::default(), |_, _| {
            ControlFlow::Continue(())
        });
        assert!(r.is_ok());
    }
}
