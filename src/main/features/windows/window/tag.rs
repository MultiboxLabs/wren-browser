// What a Browser carries in Chromium's session, its session tag: the window
// and place it was in, so a restore puts it back (windows/session.rs). It
// reads "<window key>/<place>". A place is a space's ID, as it always was, or
// a profile's (place.rs). One written by an earlier version may have more
// after a "|", which is passed over.

use wren::Browser;

use super::Place;

/// A Browser's tag, read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tag {
    /// The key of the window it is in, and its place there.
    pub window: Option<(String, Place)>,
}

impl Tag {
    /// `browser`'s tag; empty if it has none.
    pub fn of(browser: &Browser) -> Tag {
        Tag::parse(&browser.session_tag())
    }

    /// Makes this `browser`'s tag.
    pub fn write(&self, browser: &Browser) {
        if let Err(error) = browser.set_session_tag(&self.to_string()) {
            eprintln!("Wren could not tag a Browser: {error:?}");
        }
    }

    fn parse(text: &str) -> Tag {
        let window = text.split('|').next().and_then(|text| {
            let (key, place) = text.split_once('/')?;
            Some((key.to_owned(), place.parse().ok()?))
        });
        Tag { window }
    }
}

impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.window {
            Some((key, place)) => write!(f, "{key}/{place}"),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(tag: Tag) {
        assert_eq!(Tag::parse(&tag.to_string()), tag);
    }

    #[test]
    fn reads_what_it_writes() {
        round_trip(Tag::default());
        round_trip(Tag {
            window: Some(("ab12".into(), Place::Space(3))),
        });
        round_trip(Tag {
            window: Some((
                "ab12".into(),
                Place::Profile {
                    id: "Profile 1".into(),
                    off_the_record: false,
                },
            )),
        });
        assert_eq!(Tag::parse("nonsense"), Tag::default());
    }

    #[test]
    fn passes_over_the_placeholder_an_earlier_version_wrote() {
        let window = Some(("ab12".into(), Place::Space(3)));
        assert_eq!(Tag::parse("ab12/3|x/1|y"), Tag { window });
        assert_eq!(Tag::parse("|x/1|y"), Tag::default());
    }
}
