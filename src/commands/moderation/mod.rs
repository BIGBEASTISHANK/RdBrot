macro_rules! RegisterCommands {
    ($($CMD:ident),* $(,)?) => {
        $(pub mod $CMD;)*

        pub fn AllCommands() -> Vec<rdbrot::Command> {
            vec![$($CMD::init()),*]
        }
    };
}

RegisterCommands!(
    kick,
    ban,
    unban,
    clear,
    slowmode,
    nickname,
    mute,
    unmute,
    lock,
    unlock,
    say,
    warn,
    roleadd,
    roledel,
    deafen,
    undeafen,
    voicekick,
    movevc,
    lockdown,
);
