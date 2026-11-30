pub fn gamma(x: u32) -> u32 {
    x + 1
}

#[cfg(test)]
mod helpers;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(gamma(1), helpers::two());
    }
}
