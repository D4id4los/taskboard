//! Fixture ActionId variants for the ux-coverage.sh self-test.
pub enum ActionId {
    FixtureTap,
    // Self-test 32's over-match witness: an unrelated symbol the
    // UNESCAPED self-test 32 action cell pattern matches (the dot
    // reads as the any-char wildcard over the `X`); the escaped
    // pattern must never match it (#1585).
    FixtureXTap,
}
