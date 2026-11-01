use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Calculator",
        description: "Evaluates a math expression (+, -, *, /, %, ^, parentheses)",
        callname: "calc",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "expression",
            "Math expression to evaluate (e.g. (2 + 3) * 4)",
        )
        .required(true)
        .max_length(200),
    )
}

#[derive(Clone, Copy)]
enum Token {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
}

fn Tokenize(INPUT: &str) -> Result<Vec<Token>, &'static str> {
    let mut tokens = Vec::new();
    let CHARS: Vec<char> = INPUT.chars().collect();
    let mut idx = 0;

    while idx < CHARS.len() {
        let CH = CHARS[idx];
        if CH.is_whitespace() {
            idx += 1;
            continue;
        }
        if CH.is_ascii_digit() || CH == '.' {
            let START = idx;
            while idx < CHARS.len() && (CHARS[idx].is_ascii_digit() || CHARS[idx] == '.') {
                idx += 1;
            }
            let SLICE: String = CHARS[START..idx].iter().collect();
            let NUM = SLICE.parse::<f64>().map_err(|_| "Invalid number")?;
            tokens.push(Token::Num(NUM));
            continue;
        }
        let TOK = match CH {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' | 'x' | 'X' => Token::Star,
            '/' => Token::Slash,
            '%' => Token::Percent,
            '^' => Token::Caret,
            '(' => Token::LParen,
            ')' => Token::RParen,
            _ => return Err("Unsupported character in expression"),
        };
        tokens.push(TOK);
        idx += 1;
    }

    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn Peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn ParseExpr(&mut self) -> Result<f64, &'static str> {
        let mut left = self.ParseTerm()?;
        while let Some(TOK) = self.Peek() {
            match TOK {
                Token::Plus => {
                    self.pos += 1;
                    left += self.ParseTerm()?;
                }
                Token::Minus => {
                    self.pos += 1;
                    left -= self.ParseTerm()?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn ParseTerm(&mut self) -> Result<f64, &'static str> {
        let mut left = self.ParsePower()?;
        while let Some(TOK) = self.Peek() {
            match TOK {
                Token::Star => {
                    self.pos += 1;
                    left *= self.ParsePower()?;
                }
                Token::Slash => {
                    self.pos += 1;
                    let RIGHT = self.ParsePower()?;
                    if RIGHT == 0.0 {
                        return Err("Division by zero");
                    }
                    left /= RIGHT;
                }
                Token::Percent => {
                    self.pos += 1;
                    let RIGHT = self.ParsePower()?;
                    if RIGHT == 0.0 {
                        return Err("Modulo by zero");
                    }
                    left %= RIGHT;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn ParsePower(&mut self) -> Result<f64, &'static str> {
        let BASE = self.ParseUnary()?;
        if let Some(Token::Caret) = self.Peek() {
            self.pos += 1;
            let EXP = self.ParsePower()?;
            return Ok(BASE.powf(EXP));
        }
        Ok(BASE)
    }

    fn ParseUnary(&mut self) -> Result<f64, &'static str> {
        match self.Peek() {
            Some(Token::Plus) => {
                self.pos += 1;
                self.ParseUnary()
            }
            Some(Token::Minus) => {
                self.pos += 1;
                Ok(-self.ParseUnary()?)
            }
            _ => self.ParsePrimary(),
        }
    }

    fn ParsePrimary(&mut self) -> Result<f64, &'static str> {
        match self.Peek() {
            Some(Token::Num(N)) => {
                self.pos += 1;
                Ok(N)
            }
            Some(Token::LParen) => {
                self.pos += 1;
                let VAL = self.ParseExpr()?;
                match self.Peek() {
                    Some(Token::RParen) => {
                        self.pos += 1;
                        Ok(VAL)
                    }
                    _ => Err("Missing closing parenthesis"),
                }
            }
            _ => Err("Unexpected token in expression"),
        }
    }
}

fn Evaluate(EXPR: &str) -> Result<f64, &'static str> {
    let TOKENS = Tokenize(EXPR)?;
    if TOKENS.is_empty() {
        return Err("Empty expression");
    }
    let mut parser = Parser {
        tokens: TOKENS,
        pos: 0,
    };
    let RESULT = parser.ParseExpr()?;
    if parser.pos != parser.tokens.len() {
        return Err("Unexpected trailing input");
    }
    if !RESULT.is_finite() {
        return Err("Result is not a finite number");
    }
    Ok(RESULT)
}

fn FormatNumber(VAL: f64) -> String {
    if (VAL - VAL.round()).abs() < 1e-12 && VAL.abs() < 1e15 {
        format!("{}", VAL.round() as i64)
    } else {
        format!("{:.6}", VAL)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let EXPR = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "expression")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .unwrap_or("");

        let RESULT = match Evaluate(EXPR) {
            Ok(VAL) => FormatNumber(VAL),
            Err(MSG) => {
                let EMBED = MakeEmbed(format!("Invalid expression: {MSG}"))
                    .color(0xDC143C)
                    .timestamp(Timestamp::now());
                let RESPONSE = CreateInteractionResponse::Message(
                    CreateInteractionResponseMessage::new()
                        .embed(EMBED)
                        .ephemeral(true),
                );
                if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                    LogError("CALC", &format!("Error responding to /calc: {ERR:?}"));
                }
                return;
            }
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Calculator")
            .description(EMBED_DIVIDER)
            .field("❯ Expression", format!("`{EXPR}`"), false)
            .field("❯ Result", format!("`{RESULT}`"), false)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("CALC", &format!("Error responding to /calc: {ERR:?}"));
        }
    })
}
