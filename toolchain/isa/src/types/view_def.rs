use std::assert_matches;

use std::range::Range;

use arbitrary_int::{traits::Integer, u40};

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

Conceptually it is a range of addresses which loads and stores are "passed through" to access memory.

R/W OP -> View -> Memory

Views are atomic, and are invalid/useless outside of its pairing.
Views must be written at even addresses so as to not overlap and be alinged.
Default is a pair of zeroed out FREEs
 */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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
        assert!(len >= 0, "Length must be greater than or equal to 0");
        View { base, length }
    }

    pub fn new_from_u64(base: u64, length: u64, writeable: bool) -> View
    {
        assert!(base < u40::MAX.value());
        assert!(length < u40::MAX.value());
        let base_tag = if writeable { VIEWBW } else { VIEWB };
        let base = Word { tag: base_tag, data: u40::new(base) };
        let length = Word { tag: VIEWL, data: u40::new(length) };
        View { base, length }
    }

    pub fn base(&self) -> u64
    {
        self.base.value() as u64
    }
    pub fn len(&self) -> u64
    {
        self.length.value() as u64
    }
    pub fn is_empty(&self) -> bool
    {
        self.len() == 0
    }
    //Returns a range of valid indices within the view.
    pub fn address_range(&self) -> Range<u64>
    {
        Range { start: self.base.value() as u64, end: (self.base.value() + (self.length.value() - 1)) as u64 }
    }

    pub fn index_range(&self) -> Range<u64>
    {
        Range { start: self.base.value() as u64, end: self.length.value() as u64 }
    }
}

#[test]
fn test_views()
{
    //5 6 7 8
    //5 + 4 - 1
    let a_base = Word { tag: VIEWB, data: u40::new(5) };
    let a_len = Word { tag: VIEWL, data: u40::new(4) };
    let view = View::new(a_base, a_len);
    println!("{:?}", view.address_range());
}
