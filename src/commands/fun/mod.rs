macro_rules! RegisterCommands {
    ($($CMD:ident),* $(,)?) => {
        $(pub mod $CMD;)*

        pub fn AllCommands() -> Vec<rdbrot::Command> {
            vec![$($CMD::init()),*]
        }
    };
}

RegisterCommands!(
    eightball,
    rps,
    binary,
    pp,
    dice,
    howgay,
    joke,
    fact,
    truth,
    dare,
    coinflip,
    ascii,
    reverse,
    choose,
    roll,
    emojify,
    hug,
    clap,
    rate,
    meme,
    pokemon,
    minecraft,
);
