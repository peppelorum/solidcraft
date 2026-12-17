//! A body Mirror whose sheet has a tear bend-end relief now mirrors the relief plane into the
//! copied flat pattern. A saved Mirror made before this change carries the old relief metadata
//! under the old fingerprint, so it is evaluated again once when the design is opened. Nothing is
//! rewritten.
