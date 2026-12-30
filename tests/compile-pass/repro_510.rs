// The hidden iterator helper must accept an outer attribute.
// https://github.com/bitflags/bitflags/issues/510

mod m {
    #[derive(Clone, Copy)]
    pub struct Y(u8);

    impl bitflags::Flags for Y {
        const FLAGS: &'static [bitflags::Flag<Y>] = &[];
        type Bits = u8;
        fn bits(&self) -> u8 {
            self.0
        }
        fn from_bits_retain(b: u8) -> Y {
            Y(b)
        }
    }

    impl Y {
        pub const fn bits(&self) -> u8 {
            self.0
        }
        pub const fn from_bits_retain(b: u8) -> Y {
            Y(b)
        }
    }

    bitflags::__impl_public_bitflags_iter! { #[allow(unused)] Y: u8, Y }
}

fn main() {}
