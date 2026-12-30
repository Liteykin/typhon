//! The kinds of token.

use typhon_base::Span;

/// Declares keywords and operators once, with their spelling.
macro_rules! kinds {
    (keywords { $($word:ident = $spelling:literal),* $(,)? } operators { $($op:ident = $sign:literal),* $(,)? }) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(u8)]
        pub enum Kind {
            $($word,)*
            Name, Int, Float, Str, Bytes,
            /// The start of an f-string or a t-string, a piece of text in it, `!r` and the like, and
            /// its end. What is between braces are normal tokens.
            Format, Template, Piece, Conversion, FormatEnd,
            Newline, Indent, Dedent, End,
            /// The lexer found a problem and kept the message.
            Error,
            $($op,)*
        }

        /// In the same order as the first names in [`crate::Symbols`].
        pub const KEYWORDS: &[(&str, Kind)] = &[$(($spelling, Kind::$word)),*];

        impl Kind {
            pub const COUNT: usize = [$(Kind::$word,)* $(Kind::$op),*].len() + 15;

            pub fn spelling(self) -> Option<&'static str> {
                match self {
                    $(Kind::$word => Some($spelling),)*
                    $(Kind::$op => Some($sign),)*
                    _ => None,
                }
            }
        }
    };
}

kinds! {
    keywords {
        False = "False", NoneValue = "None", True = "True", And = "and", As = "as", Assert = "assert",
        Async = "async", Await = "await", Break = "break", Class = "class", Continue = "continue", Def = "def",
        Del = "del", Elif = "elif", Else = "else", Except = "except", Finally = "finally", For = "for",
        From = "from", Global = "global", If = "if", Import = "import", In = "in", Is = "is", Lambda = "lambda",
        Nonlocal = "nonlocal", Not = "not", Or = "or", Pass = "pass", Raise = "raise", Return = "return",
        Try = "try", While = "while", With = "with", Yield = "yield",
    }
    operators {
        Plus = "+", Minus = "-", Star = "*", Slash = "/", Percent = "%", Amp = "&", Bar = "|", Caret = "^",
        Tilde = "~", At = "@", Less = "<", Greater = ">", Assign = "=", StarStar = "**", SlashSlash = "//",
        LessLess = "<<", GreaterGreater = ">>", LessEq = "<=", GreaterEq = ">=", EqEq = "==", NotEq = "!=",
        PlusEq = "+=", MinusEq = "-=", StarEq = "*=", SlashEq = "/=", PercentEq = "%=", AmpEq = "&=",
        BarEq = "|=", CaretEq = "^=", AtEq = "@=", StarStarEq = "**=", SlashSlashEq = "//=", LessLessEq = "<<=",
        GreaterGreaterEq = ">>=", Arrow = "->", Walrus = ":=", OpenParen = "(", CloseParen = ")",
        OpenBracket = "[", CloseBracket = "]", OpenBrace = "{", CloseBrace = "}", Comma = ",", Colon = ":",
        Dot = ".", Semicolon = ";", Ellipsis = "...",
    }
}

/// A word of the source: 16 bytes, so it travels in two registers.
#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub kind: Kind,
    /// The name, for [`Kind::Name`].
    pub sym: crate::Sym,
    pub lo: u32,
    pub hi: u32,
}

impl Token {
    pub fn span(&self) -> Span {
        Span::new(self.lo, self.hi)
    }
}
