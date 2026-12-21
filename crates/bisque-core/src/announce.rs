//! The announcer: messages for screen readers that aren't tied to a focused control ("3 results",
//! "Copied", "Item moved"), spoken through two live regions, polite and assertive.
//!
//! Follows React Aria's `LiveAnnouncer`: one polite and one assertive region for the whole app,
//! messages cleared after 7 s so a screen reader user browsing later doesn't find stale text.
//! AccessKit differs from the DOM in one way that matters: a live region is announced when its
//! *name changes*, not when children are added. So:
//! - A region shows only the latest **batch** (messages announced in the same frame), never old
//!   ones, so a message isn't read twice when another one arrives or expires.
//! - The same text announced again must still be spoken: the region text alternates a trailing
//!   no-break space, so it always changes.
//! - A flood in one frame keeps only the last [`MAX_BATCH`] messages (no wall of text).

/// How urgent a message is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Politeness {
    /// Spoken when the screen reader is idle (results counts, status).
    Polite,
    /// Interrupts (errors, time-critical alerts). Use sparingly.
    Assertive,
}

/// Seconds before a message is cleared (React Aria: 7 s).
pub const CLEAR_AFTER: f64 = 7.0;
/// Messages kept from one frame.
pub const MAX_BATCH: usize = 3;

#[derive(Clone, Debug, Default, PartialEq)]
struct Region {
    batch: Vec<String>,
    /// When the batch was started.
    at: f64,
    expires: f64,
    /// Bumped on every change; its parity picks the trailing no-break space.
    revision: u64,
}

impl Region {
    fn text(&self) -> String {
        if self.batch.is_empty() {
            return String::new();
        }
        let mut text = self.batch.join(" ");
        // The first announcement is clean text; every second one carries the marker.
        if self.revision.is_multiple_of(2) {
            text.push('\u{a0}');
        }
        text
    }
}

/// The two live regions' contents. One per app (or per window).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Announcer {
    polite: Region,
    assertive: Region,
}

impl Announcer {
    /// Announce `message`, cleared after [`CLEAR_AFTER`] seconds. Empty or blank messages are
    /// ignored. Messages announced in the same frame (same `now`) are spoken together.
    pub fn announce(&mut self, message: impl Into<String>, politeness: Politeness, now: f64) {
        self.announce_for(message, politeness, now, CLEAR_AFTER);
    }

    /// [`announce`](Self::announce) with its own lifetime in seconds.
    pub fn announce_for(&mut self, message: impl Into<String>, politeness: Politeness, now: f64, lifetime: f64) {
        let message = message.into();
        let message = message.trim();
        if message.is_empty() {
            return;
        }
        let region = self.region_mut(politeness);
        if region.batch.is_empty() || region.at != now {
            region.batch.clear();
            region.at = now;
            region.expires = now + lifetime;
        } else {
            region.expires = region.expires.max(now + lifetime);
        }
        region.batch.push(message.to_owned());
        if region.batch.len() > MAX_BATCH {
            region.batch.remove(0);
        }
        region.revision += 1;
    }

    /// Clear one region now (React Aria `clearAnnouncer`).
    pub fn clear(&mut self, politeness: Politeness) {
        let region = self.region_mut(politeness);
        if !region.batch.is_empty() {
            region.batch.clear();
            region.revision += 1;
        }
    }

    /// Expire old messages. Returns `true` if a region changed.
    pub fn tick(&mut self, now: f64) -> bool {
        let mut changed = false;
        for region in [&mut self.polite, &mut self.assertive] {
            if !region.batch.is_empty() && now >= region.expires {
                region.batch.clear();
                region.revision += 1;
                changed = true;
            }
        }
        changed
    }

    /// The text the region's accessibility node should carry as its name.
    pub fn text(&self, politeness: Politeness) -> String {
        self.region(politeness).text()
    }

    /// Changes whenever the region's text does (for change detection).
    pub fn revision(&self, politeness: Politeness) -> u64 {
        self.region(politeness).revision
    }

    /// When the next message expires: repaint then.
    pub fn next_deadline(&self) -> Option<f64> {
        [&self.polite, &self.assertive].into_iter().filter(|r| !r.batch.is_empty()).map(|r| r.expires).reduce(f64::min)
    }

    fn region(&self, politeness: Politeness) -> &Region {
        match politeness {
            Politeness::Polite => &self.polite,
            Politeness::Assertive => &self.assertive,
        }
    }

    fn region_mut(&mut self, politeness: Politeness) -> &mut Region {
        match politeness {
            Politeness::Polite => &mut self.polite,
            Politeness::Assertive => &mut self.assertive,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Politeness::*;
    use super::*;

    #[test]
    fn announces_into_the_right_region() {
        let mut a = Announcer::default();
        a.announce("3 results", Polite, 0.0);
        a.announce("Connection lost", Assertive, 0.0);
        assert_eq!(a.text(Polite).trim_end(), "3 results");
        assert_eq!(a.text(Assertive).trim_end(), "Connection lost");
    }

    #[test]
    fn react_aria_clears_after_seven_seconds() {
        let mut a = Announcer::default();
        a.announce("Saved", Polite, 1.0);
        assert_eq!(a.next_deadline(), Some(8.0));
        assert!(!a.tick(7.999));
        assert!(a.tick(8.0));
        assert_eq!(a.text(Polite), "");
        assert_eq!(a.next_deadline(), None);
    }

    #[test]
    fn the_same_message_twice_is_spoken_twice() {
        let mut a = Announcer::default();
        a.announce("Copied", Polite, 0.0);
        let first = a.text(Polite);
        a.announce("Copied", Polite, 1.0);
        assert_ne!(a.text(Polite), first, "the name must change or AT stays silent");
        assert_eq!(a.text(Polite).trim_end_matches('\u{a0}'), "Copied");
    }

    #[test]
    fn a_later_message_replaces_the_batch_so_nothing_is_read_twice() {
        let mut a = Announcer::default();
        a.announce("3 results", Polite, 0.0);
        a.announce("2 results", Polite, 0.5);
        assert_eq!(a.text(Polite).trim_end(), "2 results");
    }

    #[test]
    fn messages_in_one_frame_are_spoken_together() {
        let mut a = Announcer::default();
        a.announce("Moved Apple.", Polite, 2.0);
        a.announce("Now 3 of 5.", Polite, 2.0);
        assert_eq!(a.text(Polite).trim_end(), "Moved Apple. Now 3 of 5.");
    }

    #[test]
    fn a_flood_keeps_only_the_last_few() {
        let mut a = Announcer::default();
        for i in 0..10_000 {
            a.announce(format!("m{i}"), Polite, 0.0);
        }
        assert_eq!(a.text(Polite).trim_end(), "m9997 m9998 m9999");
    }

    #[test]
    fn empty_messages_are_ignored_and_clear_works() {
        let mut a = Announcer::default();
        a.announce("   ", Polite, 0.0);
        assert_eq!((a.text(Polite), a.revision(Polite)), (String::new(), 0));
        a.announce("x", Assertive, 0.0);
        a.clear(Assertive);
        assert_eq!(a.text(Assertive), "");
        assert_eq!(a.next_deadline(), None);
    }

    #[test]
    fn regions_expire_independently() {
        let mut a = Announcer::default();
        a.announce("a", Polite, 0.0);
        a.announce_for("b", Assertive, 0.0, 1.0);
        a.tick(1.0);
        assert_eq!((a.text(Polite).trim_end(), a.text(Assertive).as_str()), ("a", ""));
    }
}
