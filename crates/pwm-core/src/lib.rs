pub const APP_NAME: &str = "pwm";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_app_name() {
        assert_eq!(APP_NAME, "pwm");
    }
}
