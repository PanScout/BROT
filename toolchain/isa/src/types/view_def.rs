use std::assert_matches;

use crate::{
    TypeLabel::{VIEWB, VIEWBW, VIEWL},
    Word,
};

/*
Views are defined in two words:
1. The base, which is either a VIEWB or VIEWBW holding the address of the first element,
and write permissions.
2. The length, which is a VIEWL holding the the number of elements in it.
3. Both words are structurally just 40 bit unsigned integers with the tag holding the interesting behavior in it.

Views are atomic, and are invalid/useless outside of its pairing.
Views must be written at even addresses so as to not overlap and be alinged.
 */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View
{
    base: Word,
    length: Word,
}

impl View
{
    pub fn new(base: Word, length: Word) -> View
    {
        assert_matches!(base.tag, VIEWB | VIEWBW, "Base is wrong! Got '{}', requires either a VIEWB or VIEWB", base.tag);
        assert_matches!(length.tag, VIEWL, "Length word is not a VIEWB, got '{}'", length.tag);
        let (base_address, len) = (base.value(), length.value());
        assert!(base_address > -1 && len > -1, "Base/Length is negative? This is sign extension bug in .value()");
        assert!(len >= base_address, "Length must be greater than or equal to the base address");
        View { base, length }
    }

    pub fn base(&self) -> i64
    {
        self.base.value()
    }
    pub fn len(&self) -> i64
    {
        self.length.value()
    }
    pub fn is_empty(&self) -> bool
    {
        self.len() == 0
    }
}
