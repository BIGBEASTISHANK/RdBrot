macro_rules! RegisterCommands {
    ($($CMD:ident),* $(,)?) => {
        $(pub mod $CMD;)*

        pub fn AllCommands() -> Vec<rdbrot::Command> {
            vec![$($CMD::init()),*]
        }
    };
}

RegisterCommands!(
    ping,
    avatar,
    uptime,
    servericon,
    whois,
    membercount,
    calc,
    serverinfo,
    channelinfo,
    roleinfo,
    embed,
    invitebot,
    bugreport,
    emojilist,
    urban,
    botinfo,
);
