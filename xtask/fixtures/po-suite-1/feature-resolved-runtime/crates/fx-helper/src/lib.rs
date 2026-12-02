pub fn id() -> &'static str {
    #[cfg(feature = "rt")]
    {
        asupersync::ID
    }
    #[cfg(not(feature = "rt"))]
    {
        "fx-helper-pure"
    }
}
