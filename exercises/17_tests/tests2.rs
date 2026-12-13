// Calculates the power of 2 using a bit shift.
// `1 << n` is equivalent to "2 to the power of n".
fn power_of_2(n: u8) -> u64 {
    1 << n
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn you_can_assert_eq() {
        // TODO: Test the function `power_of_2` with some values.
        assert_eq!(256, power_of_2(8));
        assert_eq!(65_536, power_of_2(16));
        assert_eq!(4_294_967_296, power_of_2(32));
        assert_eq!(9_223_372_036_854_775_808, power_of_2(63));
    }
}
