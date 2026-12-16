#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackId(u64);

impl PackId {
    pub const fn from_raw(id: i64) -> Self {
        Self(id.cast_unsigned())
    }

    pub const fn creator_id(self) -> u64 {
        self.0 >> 32
    }

    pub fn increment_id(self) -> Option<u32> {
        let reserved = (self.0 >> 24) & 0xFF;
        if reserved == 0 {
            u32::try_from(self.0 & 0x00FF_FFFF).ok()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(creator: u64, low: u64) -> PackId {
        PackId::from_raw(((creator << 32) | low).cast_signed())
    }

    #[test]
    fn splits_creator_and_increment() {
        let id = pack(93_602_376, 2);

        assert_eq!(id.creator_id(), 93_602_376);
        assert_eq!(id.increment_id(), Some(2));
    }

    #[test]
    fn increment_is_unavailable_when_reserved_bits_are_set() {
        assert_eq!(pack(93_602_376, 0x0100_0002).increment_id(), None);
    }

    #[test]
    fn largest_increment_fits_below_the_reserved_byte() {
        assert_eq!(pack(1, 0x00FF_FFFF).increment_id(), Some(0x00FF_FFFF));
    }

    #[test]
    fn creator_above_i32_max_is_not_sign_extended() {
        let id = pack(3_000_000_000, 5);

        assert_eq!(id.creator_id(), 3_000_000_000);
        assert_eq!(id.increment_id(), Some(5));
    }
}
