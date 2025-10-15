pub trait BitGet {
    fn get_bit(&self, offset: isize) -> bool;
}

pub trait BitSet {
    fn set_bit(&mut self, offset: isize, state: bool);
}

macro_rules! impl_bit_traits_for {
    ($($t:ty),*) => {
        $(
            impl BitGet for $t {
                #[inline]
                fn get_bit(&self, offset: isize) -> bool {
                    let bits = core::mem::size_of::<$t>() as isize * 8;
                    let real_offset = if offset < 0 { bits + offset } else { offset };
                    if real_offset < 0 || real_offset >= bits {
                        return false;
                    }
                    let mask: $t = 1 << real_offset;
                    (*self & mask) != 0
                }
            }

            impl BitSet for $t {
                #[inline]
                fn set_bit(&mut self, offset: isize, state: bool) {
                    let bits = core::mem::size_of::<$t>() as isize * 8;
                    let real_offset = if offset < 0 { bits + offset } else { offset };
                    if real_offset < 0 || real_offset >= bits {
                        return;
                    }
                    let mask: $t = 1 << real_offset;
                    if state {
                        *self |= mask;
                    } else {
                        *self &= !mask;
                    }
                }
            }
        )*
    };
}

// Implement for all integer types
impl_bit_traits_for!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);