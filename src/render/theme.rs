//! Terminal colors are presentation choices, separate from document semantics.

use katex_native::Color;

use crate::highlight::Highlight;
use crate::layout::{Role, Style};

#[derive(Clone, Copy)]
pub struct Theme {
    pub light: bool,
}

impl Theme {
    pub fn colors(self, style: Style) -> (u8, Option<u8>) {
        let body = if self.light { 238 } else { 252 };
        let muted = if self.light { 243 } else { 245 };
        let panel = if self.light { 254 } else { 236 };
        let accent = if self.light { 25 } else { 81 };
        let mut colors = match style.role {
            Role::Heading(1) => (231, Some(if self.light { 61 } else { 63 })),
            Role::Heading(2) => (accent, None),
            Role::Heading(_) => (if self.light { 61 } else { 147 }, None),
            Role::CodeBlock => (
                style.syntax.map_or(body, |token| self.token(token)),
                Some(panel),
            ),
            Role::CodeLineNumber => (muted, Some(panel)),
            Role::ListMarker => (if self.light { 29 } else { 114 }, None),
            Role::QuoteMarker | Role::Rule | Role::TableBorder => {
                (if self.light { 245 } else { 240 }, None)
            }
            Role::TableHeader => (accent, None),
            Role::Alert(kind) => {
                use pulldown_cmark::BlockQuoteKind::*;
                let (dark, light) = match kind {
                    Note => (81, 25),
                    Tip => (114, 28),
                    Important => (177, 90),
                    Warning => (222, 94),
                    Caution => (210, 124),
                };
                (if self.light { light } else { dark }, None)
            }
            Role::LinkTarget | Role::MathSource => (muted, None),
            Role::Body if style.bold => (if self.light { 94 } else { 222 }, None),
            Role::Body if style.quote_depth > 0 => (muted, None),
            Role::Body => (body, None),
        };
        if style.link {
            colors.0 = if self.light { 29 } else { 86 };
        }
        if style.code && style.role != Role::CodeBlock {
            colors = (if self.light { 130 } else { 210 }, Some(panel));
        }
        colors
    }

    fn token(self, token: Highlight) -> u8 {
        use Highlight::*;
        let (dark, light) = match token {
            Keyword => (176, 90),
            Function => (81, 25),
            Type => (222, 94),
            String => (114, 28),
            Escape => (215, 130),
            Number | Constant => (215, 130),
            Comment => (245, 243),
            Property | Attribute => (117, 24),
            Tag => (210, 124),
            Label => (180, 94),
            Operator => (153, 25),
            Punctuation => (250, 240),
        };
        if self.light { light } else { dark }
    }

    pub fn ink(self, style: Style) -> Color {
        let (index, _) = self.colors(Style {
            code: false,
            ..style
        });
        let (r, g, b) = if index >= 232 {
            let channel = 8 + 10 * (index - 232);
            (channel, channel, channel)
        } else {
            let index = index.saturating_sub(16);
            let levels = [0, 95, 135, 175, 215, 255];
            (
                levels[usize::from(index / 36)],
                levels[usize::from(index / 6 % 6)],
                levels[usize::from(index % 6)],
            )
        };
        Color { r, g, b, a: 255 }
    }
}
