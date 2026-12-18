macro_rules! RegisterSections {
    ($($SEC:ident),* $(,)?) => {
        $(pub mod $SEC;)*

        pub fn AllCommands() -> Vec<rdbrot::Command> {
            let mut all = Vec::new();
            $(all.extend($SEC::AllCommands());)*
            all
        }
    };
}

RegisterSections!(
    general,
    fun,
    moderation,
    music,
    utility,
    owner,
);
