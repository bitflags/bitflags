//! Specialized fuzzing for flags types using `arbitrary`.

use crate::Flags;

/**
Generate some arbitrary flags value with only known bits set.
*/
pub fn arbitrary<'a, B: Flags>(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<B>
where
    B::Bits: arbitrary::Arbitrary<'a>,
{
    Ok(B::from_bits_truncate(u.arbitrary()?))
}

#[cfg(test)]
mod tests {
    use arbitrary::Arbitrary;

    bitflags! {
        #[derive(Arbitrary, Debug, PartialEq, Eq)]
        struct Color: u32 {
            const RED = 0x1;
            const GREEN = 0x2;
            const BLUE = 0x4;
        }
    }

    #[test]
    fn test_arbitrary() {
        let mut unstructured = arbitrary::Unstructured::new(&[0_u8; 256]);
        let _color = Color::arbitrary(&mut unstructured);
    }

    #[test]
    fn test_arbitrary_masks_unknown_bits() {
        // Random bits almost always contain unknown bits for sparse flags;
        // generation should mask them off instead of failing.
        let mut unstructured = arbitrary::Unstructured::new(&[0xff_u8; 256]);
        let color = Color::arbitrary(&mut unstructured).expect("arbitrary color");
        assert_eq!(color, Color::RED | Color::GREEN | Color::BLUE);
    }
}
