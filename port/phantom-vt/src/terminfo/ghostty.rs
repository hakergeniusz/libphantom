// SPDX-License-Identifier: MIT
// Upstream: src/terminfo/ghostty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ghostty's terminfo entry.
//! Data entries below are copied verbatim from the upstream file (comments included).

use super::source::{Capability, Source, Value};


/// Ghostty's terminfo entry.
pub const ghostty: Source = Source {
    names: &[
        // We support the "xterm-" prefix because some poorly behaved programs
        // use this to detect if the terminal supports 256 colors and other
        // features.
        // HACK: This is a hack on a hack...we use "xterm-ghostty" to prevent
        // vim from breaking, and when we do this as the default we break
        // tcell-based applications (lazygit, aerc, etc). tcell has a bug where
        // the primary terminfo name must be the value of TERM.
        // https://github.com/gdamore/tcell/pull/639 fixes the issue but is not
        // merged yet. Consider switching these in the future.
        "xterm-ghostty",

        // The preferred name
        "ghostty",

        // The description
        "Ghostty terminal emulator",
    ],

    // NOTE: These capabilities are super underdocumented and I'm not 100%
    // I've got the list or my understanding of any in this list fully correct.
    // As we learn more, please update the comments to better explain what
    // anything means.
    //
    // I've marked some capabilities as "???" if I don't understand what they
    // mean but I just assume I support since other modern terminals do. In
    // this case, I'd love if anyone could help explain what this means and
    // verify that Ghostty does indeed support it and if not we can fix it.
    capabilities: &[
        // automatic right margin -- when reaching the end of a line, text is
        // wrapped to the next line.
        Capability { name: "am", value: Value::Boolean },

        // background color erase -- screen is erased with the background color
        Capability { name: "bce", value: Value::Boolean },

        // terminal can change color definitions, i.e. we can change the color
        // palette.
        Capability { name: "ccc", value: Value::Boolean },

        // supports changing the window title.
        Capability { name: "hs", value: Value::Boolean },

        // terminal has a meta key
        Capability { name: "km", value: Value::Boolean },

        // terminal will not echo input on the screen on its own
        Capability { name: "mc5i", value: Value::Boolean },

        // safe to move (move what?) while in insert/standout mode. (???)
        Capability { name: "mir", value: Value::Boolean },
        Capability { name: "msgr", value: Value::Boolean },

        // no pad character (???)
        Capability { name: "npc", value: Value::Boolean },

        // newline ignored after 80 cols (???)
        Capability { name: "xenl", value: Value::Boolean },

        // Terminal supports default colors
        Capability { name: "AX", value: Value::Boolean },

        // Tmux "truecolor" mode. Other programs also use this to detect
        // if the terminal supports "truecolor". This means that the terminal
        // can display 24-bit RGB colors.
        Capability { name: "Tc", value: Value::Boolean },

        // Colored underlines. https://sw.kovidgoyal.net/kitty/underlines/
        Capability { name: "Su", value: Value::Boolean },

        // Terminal supports a number of xterm extensions
        Capability { name: "XT", value: Value::Boolean },

        // Full keyboard support using Kitty's keyboard protocol:
        // https://sw.kovidgoyal.net/kitty/keyboard-protocol/
        Capability { name: "fullkbd", value: Value::Boolean },

        // Number of colors in the color palette.
        Capability { name: "colors", value: Value::Numeric(256) },

        // Number of columns in a line. Our terminal is variable width on
        // Window resize but this appears to just be the value set by most
        // terminals.
        Capability { name: "cols", value: Value::Numeric(80) },

        // Initial tabstop interval.
        Capability { name: "it", value: Value::Numeric(8) },

        // Number of lines on a page. Similar to cols this is variable width
        // but this appears to be the value set by most terminals.
        Capability { name: "lines", value: Value::Numeric(24) },

        // Number of color pairs on the screen.
        Capability { name: "pairs", value: Value::Numeric(32767) },

        // Alternate character set. This is the VT100 alternate character set.
        // I don't know what the value means, I copied this from Kitty and
        // verified with some other terminals (looks similar).
        Capability { name: "acsc", value: Value::Str("++\\,\\,--..00``aaffgghhiijjkkllmmnnooppqqrrssttuuvvwwxxyyzz{{||}}~~") },

        // Curly, dashed, etc underlines
        Capability { name: "Smulx", value: Value::Str("\\E[4:%p1%dm") },

        // Overline
        Capability { name: "Smol", value: Value::Str("\\E[53m") },
        Capability { name: "Rmol", value: Value::Str("\\E[55m") },

        // Colored underlines
        Capability { name: "Setulc", value: Value::Str("\\E[58:2::%p1%{65536}%/%d:%p1%{256}%/%{255}%&%d:%p1%{255}%&%d%;m") },

        // Cursor styles
        Capability { name: "Ss", value: Value::Str("\\E[%p1%d q") },

        // Cursor style reset (to user configured default)
        Capability { name: "Se", value: Value::Str("\\E[0 q") },

        // OSC 52 Clipboard
        Capability { name: "Ms", value: Value::Str("\\E]52;%p1%s;%p2%s\\007") },

        // Synchronized output
        Capability { name: "Sync", value: Value::Str("\\E[?2026%?%p1%{1}%-%tl%eh%;") },

        // Bracketed paste mode
        Capability { name: "BD", value: Value::Str("\\E[?2004l") },
        Capability { name: "BE", value: Value::Str("\\E[?2004h") },
        // Bracketed paste start/end
        Capability { name: "PS", value: Value::Str("\\E[200~") },
        Capability { name: "PE", value: Value::Str("\\E[201~") },

        // Mouse
        Capability { name: "XM", value: Value::Str("\\E[?1006;1000%?%p1%{1}%=%th%el%;") },
        Capability { name: "xm", value: Value::Str("\\E[<%i%p3%d;%p1%d;%p2%d;%?%p4%tM%em%;") },

        // Secondary device attributes request / response
        Capability { name: "RV", value: Value::Str("\\E[>c") },
        Capability { name: "rv", value: Value::Str("\\E\\\\[[0-9]+;[0-9]+;[0-9]+c") },

        // XTVERSION
        Capability { name: "XR", value: Value::Str("\\E[>0q") },
        Capability { name: "xr", value: Value::Str("\\EP>\\\\|[ -~]+a\\E\\\\") },

        // DECSLRM (Left/Right Margins)
        Capability { name: "Enmg", value: Value::Str("\\E[?69h") },
        Capability { name: "Dsmg", value: Value::Str("\\E[?69l") },
        Capability { name: "Clmg", value: Value::Str("\\E[s") },
        Capability { name: "Cmg", value: Value::Str("\\E[%i%p1%d;%p2%ds") },

        // Clear screen. E3 is the extension to clear scrollback
        Capability { name: "clear", value: Value::Str("\\E[H\\E[2J") },
        Capability { name: "E3", value: Value::Str("\\E[3J") },

        // Focus reporting. Introduced in ncurses 6.4-20231028
        Capability { name: "fe", value: Value::Str("\\E[?1004h") },
        Capability { name: "fd", value: Value::Str("\\E[?1004l") },
        Capability { name: "kxIN", value: Value::Str("\\E[I") },
        Capability { name: "kxOUT", value: Value::Str("\\E[O") },

        // These are all capabilities that should be pretty straightforward
        // and map to input sequences.
        Capability { name: "bel", value: Value::Str("^G") },
        Capability { name: "blink", value: Value::Str("\\E[5m") },
        Capability { name: "bold", value: Value::Str("\\E[1m") },
        Capability { name: "cbt", value: Value::Str("\\E[Z") },
        Capability { name: "civis", value: Value::Str("\\E[?25l") },
        Capability { name: "cnorm", value: Value::Str("\\E[?12l\\E[?25h") },
        Capability { name: "cr", value: Value::Str("\\r") },
        Capability { name: "csr", value: Value::Str("\\E[%i%p1%d;%p2%dr") },
        Capability { name: "cub", value: Value::Str("\\E[%p1%dD") },
        Capability { name: "cub1", value: Value::Str("^H") },
        Capability { name: "cud", value: Value::Str("\\E[%p1%dB") },
        Capability { name: "cud1", value: Value::Str("^J") },
        Capability { name: "cuf", value: Value::Str("\\E[%p1%dC") },
        Capability { name: "cuf1", value: Value::Str("\\E[C") },
        Capability { name: "cup", value: Value::Str("\\E[%i%p1%d;%p2%dH") },
        Capability { name: "cuu", value: Value::Str("\\E[%p1%dA") },
        Capability { name: "cuu1", value: Value::Str("\\E[A") },
        Capability { name: "cvvis", value: Value::Str("\\E[?12;25h") },
        Capability { name: "dch", value: Value::Str("\\E[%p1%dP") },
        Capability { name: "dch1", value: Value::Str("\\E[P") },
        Capability { name: "dim", value: Value::Str("\\E[2m") },
        Capability { name: "dl", value: Value::Str("\\E[%p1%dM") },
        Capability { name: "dl1", value: Value::Str("\\E[M") },
        Capability { name: "dsl", value: Value::Str("\\E]2;\\007") },
        Capability { name: "ech", value: Value::Str("\\E[%p1%dX") },
        Capability { name: "ed", value: Value::Str("\\E[J") },
        Capability { name: "el", value: Value::Str("\\E[K") },
        Capability { name: "el1", value: Value::Str("\\E[1K") },
        Capability { name: "flash", value: Value::Str("\\E[?5h$<100/>\\E[?5l") },
        Capability { name: "fsl", value: Value::Str("^G") },
        Capability { name: "home", value: Value::Str("\\E[H") },
        Capability { name: "hpa", value: Value::Str("\\E[%i%p1%dG") },
        Capability { name: "ht", value: Value::Str("^I") },
        Capability { name: "hts", value: Value::Str("\\EH") },
        Capability { name: "ich", value: Value::Str("\\E[%p1%d@") },
        Capability { name: "ich1", value: Value::Str("\\E[@") },
        Capability { name: "il", value: Value::Str("\\E[%p1%dL") },
        Capability { name: "il1", value: Value::Str("\\E[L") },
        Capability { name: "ind", value: Value::Str("\\n") },
        Capability { name: "indn", value: Value::Str("\\E[%p1%dS") },
        Capability { name: "initc", value: Value::Str("\\E]4;%p1%d;rgb\\:%p2%{255}%*%{1000}%/%2.2X/%p3%{255}%*%{1000}%/%2.2X/%p4%{255}%*%{1000}%/%2.2X\\E\\\\") },
        Capability { name: "invis", value: Value::Str("\\E[8m") },
        Capability { name: "oc", value: Value::Str("\\E]104\\007") },
        Capability { name: "op", value: Value::Str("\\E[39;49m") },
        Capability { name: "rc", value: Value::Str("\\E8") },
        Capability { name: "rep", value: Value::Str("%p1%c\\E[%p2%{1}%-%db") },
        Capability { name: "rev", value: Value::Str("\\E[7m") },
        Capability { name: "ri", value: Value::Str("\\EM") },
        Capability { name: "rin", value: Value::Str("\\E[%p1%dT") },
        Capability { name: "ritm", value: Value::Str("\\E[23m") },
        Capability { name: "rmacs", value: Value::Str("\\E(B") },
        Capability { name: "rmam", value: Value::Str("\\E[?7l") },
        Capability { name: "rmcup", value: Value::Str("\\E[?1049l") },
        Capability { name: "rmir", value: Value::Str("\\E[4l") },
        Capability { name: "rmkx", value: Value::Str("\\E[?1l\\E>") },
        Capability { name: "rmso", value: Value::Str("\\E[27m") },
        Capability { name: "rmul", value: Value::Str("\\E[24m") },
        Capability { name: "rmxx", value: Value::Str("\\E[29m") },
        Capability { name: "setab", value: Value::Str("\\E[%?%p1%{8}%<%t4%p1%d%e%p1%{16}%<%t10%p1%{8}%-%d%e48;5;%p1%d%;m") },
        Capability { name: "setaf", value: Value::Str("\\E[%?%p1%{8}%<%t3%p1%d%e%p1%{16}%<%t9%p1%{8}%-%d%e38;5;%p1%d%;m") },
        Capability { name: "setrgbb", value: Value::Str("\\E[48:2:%p1%d:%p2%d:%p3%dm") },
        Capability { name: "setrgbf", value: Value::Str("\\E[38:2:%p1%d:%p2%d:%p3%dm") },
        Capability { name: "sgr", value: Value::Str("%?%p9%t\\E(0%e\\E(B%;\\E[0%?%p6%t;1%;%?%p5%t;2%;%?%p2%t;4%;%?%p1%p3%|%t;7%;%?%p4%t;5%;%?%p7%t;8%;m") },
        Capability { name: "sgr0", value: Value::Str("\\E(B\\E[m") },
        Capability { name: "sitm", value: Value::Str("\\E[3m") },
        Capability { name: "smacs", value: Value::Str("\\E(0") },
        Capability { name: "smam", value: Value::Str("\\E[?7h") },
        Capability { name: "smcup", value: Value::Str("\\E[?1049h") },
        Capability { name: "smir", value: Value::Str("\\E[4h") },
        Capability { name: "smkx", value: Value::Str("\\E[?1h\\E=") },
        Capability { name: "smso", value: Value::Str("\\E[7m") },
        Capability { name: "smul", value: Value::Str("\\E[4m") },
        Capability { name: "smxx", value: Value::Str("\\E[9m") },
        Capability { name: "tbc", value: Value::Str("\\E[3g") },
        Capability { name: "tsl", value: Value::Str("\\E]2;") },
        Capability { name: "u6", value: Value::Str("\\E[%i%d;%dR") },
        Capability { name: "u7", value: Value::Str("\\E[6n") },
        Capability { name: "u8", value: Value::Str("\\E[?%[;0123456789]c") },
        Capability { name: "u9", value: Value::Str("\\E[c") },
        Capability { name: "vpa", value: Value::Str("\\E[%i%p1%dd") },

        //-----------------------------------------------------------
        // Completely unvalidated entries that are blindly copied from
        // other terminals (Kitty, Wezterm, Alacritty) and may or may not
        // actually work with Ghostty. todo is to validate these!

        Capability { name: "kDC", value: Value::Str("\\E[3;2~") },
        Capability { name: "kDC3", value: Value::Str("\\E[3;3~") },
        Capability { name: "kDC4", value: Value::Str("\\E[3;4~") },
        Capability { name: "kDC5", value: Value::Str("\\E[3;5~") },
        Capability { name: "kDC6", value: Value::Str("\\E[3;6~") },
        Capability { name: "kDC7", value: Value::Str("\\E[3;7~") },
        Capability { name: "kDN", value: Value::Str("\\E[1;2B") },
        Capability { name: "kDN3", value: Value::Str("\\E[1;3B") },
        Capability { name: "kDN4", value: Value::Str("\\E[1;4B") },
        Capability { name: "kDN5", value: Value::Str("\\E[1;5B") },
        Capability { name: "kDN6", value: Value::Str("\\E[1;6B") },
        Capability { name: "kDN7", value: Value::Str("\\E[1;7B") },
        Capability { name: "kEND", value: Value::Str("\\E[1;2F") },
        Capability { name: "kEND3", value: Value::Str("\\E[1;3F") },
        Capability { name: "kEND4", value: Value::Str("\\E[1;4F") },
        Capability { name: "kEND5", value: Value::Str("\\E[1;5F") },
        Capability { name: "kEND6", value: Value::Str("\\E[1;6F") },
        Capability { name: "kEND7", value: Value::Str("\\E[1;7F") },
        Capability { name: "kHOM", value: Value::Str("\\E[1;2H") },
        Capability { name: "kHOM3", value: Value::Str("\\E[1;3H") },
        Capability { name: "kHOM4", value: Value::Str("\\E[1;4H") },
        Capability { name: "kHOM5", value: Value::Str("\\E[1;5H") },
        Capability { name: "kHOM6", value: Value::Str("\\E[1;6H") },
        Capability { name: "kHOM7", value: Value::Str("\\E[1;7H") },
        Capability { name: "kIC", value: Value::Str("\\E[2;2~") },
        Capability { name: "kIC3", value: Value::Str("\\E[2;3~") },
        Capability { name: "kIC4", value: Value::Str("\\E[2;4~") },
        Capability { name: "kIC5", value: Value::Str("\\E[2;5~") },
        Capability { name: "kIC6", value: Value::Str("\\E[2;6~") },
        Capability { name: "kIC7", value: Value::Str("\\E[2;7~") },
        Capability { name: "kLFT", value: Value::Str("\\E[1;2D") },
        Capability { name: "kLFT3", value: Value::Str("\\E[1;3D") },
        Capability { name: "kLFT4", value: Value::Str("\\E[1;4D") },
        Capability { name: "kLFT5", value: Value::Str("\\E[1;5D") },
        Capability { name: "kLFT6", value: Value::Str("\\E[1;6D") },
        Capability { name: "kLFT7", value: Value::Str("\\E[1;7D") },
        Capability { name: "kNXT", value: Value::Str("\\E[6;2~") },
        Capability { name: "kNXT3", value: Value::Str("\\E[6;3~") },
        Capability { name: "kNXT4", value: Value::Str("\\E[6;4~") },
        Capability { name: "kNXT5", value: Value::Str("\\E[6;5~") },
        Capability { name: "kNXT6", value: Value::Str("\\E[6;6~") },
        Capability { name: "kNXT7", value: Value::Str("\\E[6;7~") },
        Capability { name: "kPRV", value: Value::Str("\\E[5;2~") },
        Capability { name: "kPRV3", value: Value::Str("\\E[5;3~") },
        Capability { name: "kPRV4", value: Value::Str("\\E[5;4~") },
        Capability { name: "kPRV5", value: Value::Str("\\E[5;5~") },
        Capability { name: "kPRV6", value: Value::Str("\\E[5;6~") },
        Capability { name: "kPRV7", value: Value::Str("\\E[5;7~") },
        Capability { name: "kRIT", value: Value::Str("\\E[1;2C") },
        Capability { name: "kRIT3", value: Value::Str("\\E[1;3C") },
        Capability { name: "kRIT4", value: Value::Str("\\E[1;4C") },
        Capability { name: "kRIT5", value: Value::Str("\\E[1;5C") },
        Capability { name: "kRIT6", value: Value::Str("\\E[1;6C") },
        Capability { name: "kRIT7", value: Value::Str("\\E[1;7C") },
        Capability { name: "kUP", value: Value::Str("\\E[1;2A") },
        Capability { name: "kUP3", value: Value::Str("\\E[1;3A") },
        Capability { name: "kUP4", value: Value::Str("\\E[1;4A") },
        Capability { name: "kUP5", value: Value::Str("\\E[1;5A") },
        Capability { name: "kUP6", value: Value::Str("\\E[1;6A") },
        Capability { name: "kUP7", value: Value::Str("\\E[1;7A") },
        Capability { name: "kbs", value: Value::Str("^?") },
        Capability { name: "kcbt", value: Value::Str("\\E[Z") },
        Capability { name: "kcub1", value: Value::Str("\\EOD") },
        Capability { name: "kcud1", value: Value::Str("\\EOB") },
        Capability { name: "kcuf1", value: Value::Str("\\EOC") },
        Capability { name: "kcuu1", value: Value::Str("\\EOA") },
        Capability { name: "kdch1", value: Value::Str("\\E[3~") },
        Capability { name: "kend", value: Value::Str("\\EOF") },
        Capability { name: "kent", value: Value::Str("\\EOM") },
        Capability { name: "kf1", value: Value::Str("\\EOP") },
        Capability { name: "kf10", value: Value::Str("\\E[21~") },
        Capability { name: "kf11", value: Value::Str("\\E[23~") },
        Capability { name: "kf12", value: Value::Str("\\E[24~") },
        Capability { name: "kf13", value: Value::Str("\\E[1;2P") },
        Capability { name: "kf14", value: Value::Str("\\E[1;2Q") },
        Capability { name: "kf15", value: Value::Str("\\E[1;2R") },
        Capability { name: "kf16", value: Value::Str("\\E[1;2S") },
        Capability { name: "kf17", value: Value::Str("\\E[15;2~") },
        Capability { name: "kf18", value: Value::Str("\\E[17;2~") },
        Capability { name: "kf19", value: Value::Str("\\E[18;2~") },
        Capability { name: "kf2", value: Value::Str("\\EOQ") },
        Capability { name: "kf20", value: Value::Str("\\E[19;2~") },
        Capability { name: "kf21", value: Value::Str("\\E[20;2~") },
        Capability { name: "kf22", value: Value::Str("\\E[21;2~") },
        Capability { name: "kf23", value: Value::Str("\\E[23;2~") },
        Capability { name: "kf24", value: Value::Str("\\E[24;2~") },
        Capability { name: "kf25", value: Value::Str("\\E[1;5P") },
        Capability { name: "kf26", value: Value::Str("\\E[1;5Q") },
        Capability { name: "kf27", value: Value::Str("\\E[1;5R") },
        Capability { name: "kf28", value: Value::Str("\\E[1;5S") },
        Capability { name: "kf29", value: Value::Str("\\E[15;5~") },
        Capability { name: "kf3", value: Value::Str("\\EOR") },
        Capability { name: "kf30", value: Value::Str("\\E[17;5~") },
        Capability { name: "kf31", value: Value::Str("\\E[18;5~") },
        Capability { name: "kf32", value: Value::Str("\\E[19;5~") },
        Capability { name: "kf33", value: Value::Str("\\E[20;5~") },
        Capability { name: "kf34", value: Value::Str("\\E[21;5~") },
        Capability { name: "kf35", value: Value::Str("\\E[23;5~") },
        Capability { name: "kf36", value: Value::Str("\\E[24;5~") },
        Capability { name: "kf37", value: Value::Str("\\E[1;6P") },
        Capability { name: "kf38", value: Value::Str("\\E[1;6Q") },
        Capability { name: "kf39", value: Value::Str("\\E[1;6R") },
        Capability { name: "kf4", value: Value::Str("\\EOS") },
        Capability { name: "kf40", value: Value::Str("\\E[1;6S") },
        Capability { name: "kf41", value: Value::Str("\\E[15;6~") },
        Capability { name: "kf42", value: Value::Str("\\E[17;6~") },
        Capability { name: "kf43", value: Value::Str("\\E[18;6~") },
        Capability { name: "kf44", value: Value::Str("\\E[19;6~") },
        Capability { name: "kf45", value: Value::Str("\\E[20;6~") },
        Capability { name: "kf46", value: Value::Str("\\E[21;6~") },
        Capability { name: "kf47", value: Value::Str("\\E[23;6~") },
        Capability { name: "kf48", value: Value::Str("\\E[24;6~") },
        Capability { name: "kf49", value: Value::Str("\\E[1;3P") },
        Capability { name: "kf5", value: Value::Str("\\E[15~") },
        Capability { name: "kf50", value: Value::Str("\\E[1;3Q") },
        Capability { name: "kf51", value: Value::Str("\\E[1;3R") },
        Capability { name: "kf52", value: Value::Str("\\E[1;3S") },
        Capability { name: "kf53", value: Value::Str("\\E[15;3~") },
        Capability { name: "kf54", value: Value::Str("\\E[17;3~") },
        Capability { name: "kf55", value: Value::Str("\\E[18;3~") },
        Capability { name: "kf56", value: Value::Str("\\E[19;3~") },
        Capability { name: "kf57", value: Value::Str("\\E[20;3~") },
        Capability { name: "kf58", value: Value::Str("\\E[21;3~") },
        Capability { name: "kf59", value: Value::Str("\\E[23;3~") },
        Capability { name: "kf6", value: Value::Str("\\E[17~") },
        Capability { name: "kf60", value: Value::Str("\\E[24;3~") },
        Capability { name: "kf61", value: Value::Str("\\E[1;4P") },
        Capability { name: "kf62", value: Value::Str("\\E[1;4Q") },
        Capability { name: "kf63", value: Value::Str("\\E[1;4R") },
        Capability { name: "kf7", value: Value::Str("\\E[18~") },
        Capability { name: "kf8", value: Value::Str("\\E[19~") },
        Capability { name: "kf9", value: Value::Str("\\E[20~") },
        Capability { name: "khome", value: Value::Str("\\EOH") },
        Capability { name: "kich1", value: Value::Str("\\E[2~") },
        Capability { name: "kind", value: Value::Str("\\E[1;2B") },
        Capability { name: "kmous", value: Value::Str("\\E[<") },
        Capability { name: "knp", value: Value::Str("\\E[6~") },
        Capability { name: "kpp", value: Value::Str("\\E[5~") },
        Capability { name: "kri", value: Value::Str("\\E[1;2A") },
        Capability { name: "rs1", value: Value::Str("\\E]\\E\\\\\\Ec") },
        Capability { name: "sc", value: Value::Str("\\E7") },
    ],
};

/// A content-derived version of the encoded terminfo source.
///
/// Upstream computes this at comptime by hashing the encoded source with
/// `std.hash.Wyhash` (seed 0), formatted as lowercase hex. The value below was
/// verified against the pinned Zig oracle (zig 0.17.1) and is re-derived and
/// checked by the `version_matches_encoded_source_hash` parity test.
pub const version: &str = "53950169c98035ae";

// upstream test: "encode" (@ c4b980bff796ec248a395241593779c5bfa08a29)
#[test]
fn encode() {
    // Encode
    let mut buf = Vec::with_capacity(1024 * 16);
    ghostty.encode(&mut buf).unwrap();
    assert!(!buf.is_empty());
}

// Parity signal (not an upstream test block): re-derive the content version
// from the encoded data using Zig's Wyhash (seed 0), then hex format it.
#[test]
fn version_matches_encoded_source_hash() {
    let mut encoded = Vec::with_capacity(1024 * 16);
    ghostty.encode(&mut encoded).unwrap();
    let hash = wyhash(0, &encoded);
    assert_eq!(format!("{hash:x}"), version);
    assert_eq!(encoded.len(), 4437, "encoded byte count differs from Zig oracle");
}

// Port of the relevant subset of zig/lib/std/hash/wyhash.zig:178-196, used by
// ghostty.zig:396-402 to derive `version`. Only the one-shot `hash` is needed.
const WYHASH_SECRET: [u64; 4] = [
    0xa0761d6478bd642f,
    0xe7037ed1a0b428db,
    0x8ebc6af09c88c6e3,
    0x589965cc75374cc3,
];

fn wy_mum(a: u64, b: u64) -> (u64, u64) {
    let product = (a as u128) * (b as u128);
    (product as u64, (product >> 64) as u64)
}

fn wy_mix(a: u64, b: u64) -> u64 {
    let (lo, hi) = wy_mum(a, b);
    lo ^ hi
}

fn wy_read(data: &[u8]) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[..8]);
    u64::from_le_bytes(bytes)
}

fn wy_read4(data: &[u8]) -> u64 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&data[..4]);
    u32::from_le_bytes(bytes) as u64
}

fn wyhash(seed: u64, input: &[u8]) -> u64 {
    let mut state = [0u64; 3];
    state[0] = seed ^ wy_mix(seed ^ WYHASH_SECRET[0], WYHASH_SECRET[1]);
    state[1] = state[0];
    state[2] = state[0];

    let mut a: u64;
    let mut b: u64;
    if input.len() <= 16 {
        if input.len() >= 4 {
            let end = input.len() - 4;
            let quarter = (input.len() >> 3) << 2;
            a = (wy_read4(&input[0..]) << 32) | wy_read4(&input[quarter..]);
            b = (wy_read4(&input[end..]) << 32) | wy_read4(&input[end - quarter ..]);
        } else if input.len() > 0 {
            a = ((input[0] as u64) << 16) | ((input[input.len() >> 1] as u64) << 8) | input[input.len() - 1] as u64;
            b = 0;
        } else {
            a = 0;
            b = 0;
        }
    } else {
        let mut i = 0usize;
        if input.len() >= 48 {
            while i + 48 < input.len() {
                for j in 0..3 {
                    let x = wy_read(&input[i + 8 * (2 * j) ..]);
                    let y = wy_read(&input[i + 8 * (2 * j + 1) ..]);
                    state[j] = wy_mix(x ^ WYHASH_SECRET[j + 1], y ^ state[j]);
                }
                i += 48;
            }
            state[0] ^= state[1] ^ state[2];
        }
        let rem = &input[i..];
        let mut j = 0usize;
        while j + 16 < rem.len() {
            state[0] = wy_mix(
                wy_read(&rem[j..]) ^ WYHASH_SECRET[1],
                wy_read(&rem[j + 8 ..]) ^ state[0],
            );
            j += 16;
        }
        a = wy_read(&input[input.len() - 16 ..]);
        b = wy_read(&input[input.len() - 8 ..]);
    }

    a ^= WYHASH_SECRET[1];
    b ^= state[0];
    (a, b) = wy_mum(a, b);
    wy_mix(a ^ WYHASH_SECRET[0] ^ (input.len() as u64), b ^ WYHASH_SECRET[1])
}
