use bodima::roles::Role::{Admin, Owner, Seeker};

#[test]
fn switching_accounts_does_not_transfer_ownership() {
    for (a, b) in [("alpha", "beta"), ("beta", "alpha")] {
        for role in [Seeker, Owner, Admin] {
            assert!(!role.can_edit_listing(a, b));
            assert!(!role.can_edit_saved_search(a, b));
        }
    }
}

#[test]
fn only_owners_can_edit_their_own_listings() {
    assert!(Owner.can_edit_listing("a", "a"));
    assert!(!Owner.can_edit_listing("a", "b"));
    assert!(!Owner.can_edit_listing("", ""));
    for role in [Seeker, Admin] {
        assert!(!role.can_edit_listing("a", "a"));
    }
}

#[test]
fn only_seekers_can_edit_their_own_searches() {
    assert!(Seeker.can_edit_saved_search("a", "a"));
    assert!(!Seeker.can_edit_saved_search("a", "b"));
    assert!(!Seeker.can_edit_saved_search("", ""));
    for role in [Owner, Admin] {
        assert!(!role.can_edit_saved_search("a", "a"));
    }
}
