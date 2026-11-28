// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/helpgen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Generated help-string table, equivalent to the `help_strings.zig`
//! artifact that upstream `src/helpgen.zig` emits at build time. The
//! constants below are the doc comments of the pinned upstream CLI
//! actions, config keys and keybind actions, extracted 1:1 (common leading
//! space stripped exactly as upstream `extractDocComments` does). Byte
//! parity is checked against `notes/parity/evidence/all-actions/`.

use super::ghostty::Action;

/// Generated plaintext keybind-action tables from upstream
/// `src/input/helpgen_actions.zig`, kept beside the other generated help data.
#[path = "helpgen_actions.rs"]
pub mod helpgen_actions;

const ACTION_VERSION: &str = r########"The `version` command is used to display information about Ghostty. Recognized as
either `+version` or `--version`."########;
const ACTION_HELP: &str = r########"The `help` command shows general help about Ghostty. Recognized as either
`-h`, `--help`, or like other actions `+help`.

You can also specify `--help` or `-h` along with any action such as
`+list-themes` to see help for a specific action."########;
const ACTION_LIST_FONTS: &str = r########"The `list-fonts` command is used to list all the available fonts for
Ghostty. This uses the exact same font discovery mechanism Ghostty uses to
find fonts to use.

When executed with no arguments, this will list all available fonts, sorted
by family name, then font name. If a family name is given with `--family`,
the sorting will be disabled and the results instead will be shown in the
same priority order Ghostty would use to pick a font.

Flags:

  * `--bold`: Filter results to specific bold styles. It is not guaranteed
    that only those styles are returned. They are only prioritized.

  * `--italic`: Filter results to specific italic styles. It is not guaranteed
    that only those styles are returned. They are only prioritized.

  * `--style`: Filter results based on the style string advertised by a font.
    It is not guaranteed that only those styles are returned. They are only
    prioritized.

  * `--family`: Filter results to a specific font family. The family handling
    is identical to the `font-family` set of Ghostty configuration values, so
    this can be used to debug why your desired font may not be loading."########;
const ACTION_LIST_KEYBINDS: &str = r########"The `list-keybinds` command is used to list all the available keybinds for
Ghostty.

When executed without any arguments this will list the current keybinds
loaded by the config file. If no config file is found or there aren't any
changes to the keybinds it will print out the default ones configured for
Ghostty

Flags:

  * `--default`: will print out all the default keybinds

  * `--docs`: currently does nothing, intended to print out documentation
    about the action associated with the keybinds

  * `--plain`: will disable formatting and make the output more
    friendly for Unix tooling. This is default when not printing to a tty."########;
const ACTION_LIST_THEMES: &str = r########"The `list-themes` command is used to preview or list all the available
themes for Ghostty.

If this command is run from a TTY, a TUI preview of the themes will be
shown. While in the preview, `F1` will bring up a help screen and `ESC` will
exit the preview. Other keys that can be used to navigate the preview are
listed in the help screen.

If this command is not run from a TTY, or the output is piped to another
command, a plain list of theme names will be printed to the screen. A plain
list can be forced using the `--plain` CLI flag.

Two different directories will be searched for themes.

The first directory is the `themes` subdirectory of your Ghostty
configuration directory. This is `$XDG_CONFIG_HOME/ghostty/themes` or
`~/.config/ghostty/themes`.

The second directory is the `themes` subdirectory of the Ghostty resources
directory. Ghostty ships with a multitude of themes that will be installed
into this directory. On macOS, this directory is the
`Ghostty.app/Contents/Resources/ghostty/themes`. On Linux, this directory
is the `share/ghostty/themes` (wherever you installed the Ghostty "share"
directory). If you're running Ghostty from the source, this is the
`zig-out/share/ghostty/themes` directory.

You can also set the `GHOSTTY_RESOURCES_DIR` environment variable to point
to the resources directory.

Flags:

  * `--path`: Show the full path to the theme.

  * `--plain`: Force a plain listing of themes.

  * `--color`: Specify the color scheme of the themes included in the list.
               This can be `dark`, `light`, or `all`. The default is `all`."########;
const ACTION_LIST_COLORS: &str = r########"The `list-colors` command is used to list all the named RGB colors in
Ghostty.

Flags:

  * `--plain`: will disable formatting and make the output more
    friendly for Unix tooling. This is default when not printing to a tty."########;
const ACTION_LIST_ACTIONS: &str = r########"The `list-actions` command is used to list all the available keybind
actions for Ghostty. These are distinct from the CLI Actions which can
be listed via `+help`

Flags:

  * `--docs`: will print out the documentation for each action."########;
const ACTION_SSH: &str = r########"Wrap `ssh` to automatically configure Ghostty terminal integration on
remote hosts.

Any arguments that aren't recognized as `+ssh` flags are passed to
the real `ssh` binary unchanged. You can use `--` as an explicit
disambiguator if needed, though it's almost never required: `ssh`
has no long flags, and `+ssh` defines no short flags, so there's
nothing to collide.

This is typically called via Ghostty's shell integration. When
`shell-integration-features` includes `ssh-env` or `ssh-terminfo`,
each shell defines an `ssh` function that runs:

    ghostty +ssh <flags> -- "$@"

You can also run `ghostty +ssh` directly, or alias it yourself (e.g.
`alias ssh='ghostty +ssh --'`) if you prefer not to use the shell
integration.

Before it starts `ssh`, `+ssh` can do two pieces of setup. Both are
on by default, and each has its own flag:

  1. **Forward Ghostty's environment** (`--forward-env`). Asks `ssh` to
     send `COLORTERM`, `TERM_PROGRAM`, and `TERM_PROGRAM_VERSION` to the
     remote host using `SendEnv`. Programs on the remote host can use
     these to tell that they're running inside Ghostty. The remote
     server only accepts them if its `sshd_config` allows them:

         AcceptEnv COLORTERM TERM_PROGRAM TERM_PROGRAM_VERSION

  2. **Install Ghostty's terminfo** (`--terminfo`). The first time you
     connect to a host, `+ssh` copies Ghostty's terminfo entry to it and
     compiles it with `tic`. This teaches programs on the remote host
     how to use the `xterm-ghostty` terminal type. Successful installs
     are cached (see `ghostty +ssh-cache`), so later connections to the
     same host skip this step.

SSH authentication messages remain visible during setup, including
keyboard-interactive prompts and instructions. Remote installer stderr
stays quiet unless `--verbose` is enabled.

When either flag is enabled, `+ssh` also sets `TERM` for the remote
session:

  * `xterm-ghostty` if the terminfo entry was just installed, or if the
    host is already in the cache.

  * `xterm-256color` in every other case. This includes
    `--terminfo=false` and installs that fail, for example because the
    remote host has no `tic`. A failed install prints a warning, and the
    connection continues. Almost every system knows `xterm-256color`,
    so it's a safe fallback.

`+ssh` sets `TERM` in the environment of the `ssh` process instead of
passing `-o SetEnv=TERM=...`. `ssh` always sends `TERM` when it opens a
remote terminal, so the server doesn't need to allow it with
`AcceptEnv`. This also keeps any `SetEnv` lines in your `~/.ssh/config`
working. `ssh` only uses the first `SetEnv` it finds, so a `SetEnv` on
the command line would quietly replace yours.

When both flags are disabled, `+ssh` leaves `TERM` alone and runs
`ssh` with your environment unchanged.

Flags:

  * `--forward-env=<bool>`: Send `COLORTERM`, `TERM_PROGRAM`, and
    `TERM_PROGRAM_VERSION` to the remote host. Default: `true`.

  * `--terminfo=<bool>`: Install Ghostty's terminfo on the first
    connection to each host, and use `xterm-ghostty` as `TERM` when it's
    available. Default: `true`.

  * `--cache=<bool>`: Use the terminfo install cache. Default: `true`.
    When `false`, both the cache read (skip-if-installed) and the
    cache write (record-on-success) are bypassed, and every
    connection performs the install. To one-shot reinstall a single
    host while keeping the cache in use, prefer `ghostty +ssh-cache
    --remove=<host>` followed by a normal connection.

  * `--ssh=<path>`: Path to the `ssh` binary to execute. Default: the
    first `ssh` found on `PATH`.

  * `--verbose`: Print +ssh status lines to stderr, and surface
    remote stderr during the terminfo install.

Examples:

    # Basic invocation using defaults:
    ghostty +ssh user@example.com

    # Forward Ghostty env vars but skip the terminfo install.
    # The remote session uses TERM=xterm-256color:
    ghostty +ssh --terminfo=false user@example.com

    # Install terminfo but don't send any extra env vars:
    ghostty +ssh --forward-env=false user@example.com

    # SetEnv lines in your ssh config still apply. With this entry in
    # ~/.ssh/config:
    #
    #   Host dev
    #       SetEnv EDITOR=vim
    #
    # ssh still sends EDITOR=vim, along with the TERM chosen by +ssh:
    ghostty +ssh dev

    # `ssh` flags (short-form `-p`, etc.) pass through unchanged:
    ghostty +ssh -p 2222 -i ~/.ssh/id_ed25519 user@example.com

    # Use `--` explicitly if your ssh args might collide with our flags:
    ghostty +ssh -- --some-rare-ssh-arg user@example.com

Pass `--verbose` to see what `+ssh` is doing. For cache inspection
and management, see `ghostty +ssh-cache`.

Available since: 1.4.0"########;
const ACTION_SSH_CACHE: &str = r########"Manage the SSH terminfo cache for automatic remote host setup.

The `+ssh` action installs Ghostty's terminfo on remote hosts and records
each success in this cache so it doesn't re-upload on later connections.
(`+ssh` runs automatically from the shell integration when
`shell-integration-features` includes `ssh-terminfo`.) This command
inspects and maintains that cache.

The cache stores destinations (a hostname or user@hostname) along with
timestamps. A destination on a port other than 22 carries it as a
`:port` suffix (`user@hostname:2222`, or `user@[2001:db8::1]:2222` for an
IPv6 address), since each port can be a different machine.

A positional destination queries the cache: `user@hostname` shows that
exact entry, while a bare `hostname` shows every cached entry for that
host regardless of user and port, and a bare `hostname:port` every entry
for that port. With no destination and no action, the entire cache is
listed. A query that matches nothing exits 1.

At most one action (`--clear`, `--add`, `--remove`, or `--prune`) may be
specified, and not together with a positional destination; combining them
is an error.

`--prune` takes a duration with unit suffixes (`s`, `m`, `h`, `d`, `w`,
`y`) and removes every entry older than it, e.g. `--prune=30d`,
`--prune=6h`, `--prune=1y`.

Examples:

    ghostty +ssh-cache                           # List all cached destinations
    ghostty +ssh-cache user@example.com          # Show that destination
    ghostty +ssh-cache example.com               # Show all users on that host
    ghostty +ssh-cache user@example.com:2222     # Show that destination on port 2222
    ghostty +ssh-cache --add=user@example.com    # Manually add a destination
    ghostty +ssh-cache --remove=user@example.com # Remove a destination
    ghostty +ssh-cache --prune=30d               # Remove entries older than 30 days
    ghostty +ssh-cache --clear                   # Clear entire cache"########;
const ACTION_EDIT_CONFIG: &str = r########"The `edit-config` command opens the Ghostty configuration file in the
editor specified by the `$VISUAL` or `$EDITOR` environment variables.

IMPORTANT: This command will not reload the configuration after
editing. You will need to manually reload the configuration using the
application menu, configured keybind, or by restarting Ghostty. We
plan to auto-reload in the future, but Ghostty isn't capable of
this yet.

The filepath opened is the default user-specific configuration
file, which is typically located at `$XDG_CONFIG_HOME/ghostty/config.ghostty`.
On macOS, this may also be located at
`~/Library/Application Support/com.mitchellh.ghostty/config.ghostty`.
On macOS, whichever path exists and is non-empty will be prioritized,
prioritizing the Application Support directory if neither are
non-empty.

This command prefers the `$VISUAL` environment variable over `$EDITOR`,
if both are set. If neither are set, it will print an error
and exit."########;
const ACTION_SHOW_CONFIG: &str = r########"The `show-config` command shows the current configuration in a valid Ghostty
configuration file format.

When executed without any arguments this will output the current
configuration that is different from the default configuration. If you're
using the default configuration this will output nothing.

If you are a new user and want to see all available options with
documentation, run `ghostty +show-config --default --docs`.

The output is not in any specific order, but the order should be consistent
between runs. The output is not guaranteed to be exactly match the input
configuration files, but it will result in the same behavior. Comments,
whitespace, and other formatting is not preserved from user configuration
files.

Flags:

  * `--default`: Show the default configuration instead of loading
    the user configuration.

  * `--changes-only`: Only show the options that have been changed
    from the default. This has no effect if `--default` is specified.

  * `--docs`: Print the documentation above each option as a comment,
    This is very noisy but is very useful to learn about available
    options, especially paired with `--default`.

  * `--no-pager`: Disable automatic paging of output."########;
const ACTION_EXPLAIN_CONFIG: &str = r########"The `explain-config` command prints the documentation for a single
Ghostty configuration option or keybind action.

Examples:

  ghostty +explain-config font-size
  ghostty +explain-config copy_to_clipboard
  ghostty +explain-config --option=font-size
  ghostty +explain-config --keybind=copy_to_clipboard

Flags:

  * `--option`: The name of the configuration option to explain.
  * `--keybind`: The name of the keybind action to explain.
  * `--no-pager`: Disable automatic paging of output."########;
const ACTION_VALIDATE_CONFIG: &str = r########"The `validate-config` command is used to validate a Ghostty config file.

When executed without any arguments, this will load the config from the default
location.

Flags:

  * `--config-file`: can be passed to validate a specific target config file in
    a non-default location"########;
const ACTION_SHOW_FACE: &str = r########"The `show-face` command shows what font face Ghostty will use to render a
specific codepoint. Note that this command does not take into consideration
grapheme clustering or any other Unicode features that might modify the
presentation of a codepoint, so this may show a different font face than
Ghostty uses to render a codepoint in a terminal session.

Flags:

  * `--cp`: Find the face for a single codepoint. The codepoint may be specified
    in decimal (`--cp=65`), hexadecimal (`--cp=0x41`), octal (`--cp=0o101`), or
    binary (`--cp=0b1000001`).

  * `--string`: Find the face for all of the codepoints in a string. The
    string must be a valid UTF-8 sequence.

  * `--style`: Search for a specific style. Valid options are `regular`, `bold`,
    `italic`, and `bold_italic`.

  * `--presentation`: If set, force searching for a specific presentation
    style. Valid options are `text` and `emoji`. If unset, the presentation
    style of a codepoint will be inferred from the Unicode standard."########;
const ACTION_CRASH_REPORT: &str = r########"The `crash-report` command is used to inspect and send crash reports.

When executed without any arguments, this will list existing crash reports.

This command currently only supports listing crash reports. Viewing
and sending crash reports is unimplemented and will be added in the future."########;
const ACTION_BOO: &str = r########"The `boo` command is used to display the animation from the Ghostty website in the terminal"########;
const ACTION_NEW_WINDOW: &str = r########"The `new-window` will use native platform IPC to open up a new window in a
running instance of Ghostty.

If the `--class` flag is not set, the `new-window` command will try and
connect to a running instance of Ghostty based on what optimizations the
Ghostty CLI was compiled with. Otherwise the `new-window` command will try
and contact a running Ghostty instance that was configured with the same
`class` as was given on the command line.

All of the arguments after the `+new-window` argument (except for the
`--class` flag) will be sent to the remote Ghostty instance and will be
parsed as command line flags. These flags will override certain settings
when creating the first surface in the new window. Currently, only
`--working-directory`, `--command`, `--shell-integration=<mode>`, and
`--title` are supported. `-e` will also work as an alias for `--command`, except that if
`-e` is found on the command line all following arguments will become part
of the command and no more arguments will be parsed for configuration
settings.

If `--working-directory` is found on the command line and is a relative
path (i.e. doesn't start with `/`) it will be resolved to an absolute path
relative to the current working directory that the `ghostty +new-window`
command is run from. `~/` prefixes will also be expanded to the user's home
directory.

If `--working-directory` is _not_ found on the command line, the working
directory that `ghostty +new-window` is run from will be passed to Ghostty.

GTK uses an application ID to identify instances of applications. If Ghostty
is compiled with release optimizations, the default application ID will be
`com.mitchellh.ghostty`. If Ghostty is compiled with debug optimizations,
the default application ID will be `com.mitchellh.ghostty-debug`.  The
`class` configuration entry can be used to set up a custom application
ID. The class name must follow the requirements defined [in the GTK
documentation](https://docs.gtk.org/gio/type_func.Application.id_is_valid.html)
or it will be ignored and Ghostty will use the default as defined above.

On GTK, D-Bus activation must be properly configured. Ghostty does not need
to be running for this to open a new window, making it suitable for binding
to keys in your window manager (if other methods for configuring global
shortcuts are unavailable). D-Bus will handle launching a new instance
of Ghostty if it is not already running. See the Ghostty website for
information on properly configuring D-Bus activation.

Only supported on GTK.

Flags:

  * `--class=<class>`: If set, open up a new window in a custom instance of
    Ghostty. The class must be a valid GTK application ID.

  * `--command`: The command to be executed in the first surface of the new window.

  * `--shell-integration=<mode>`: Whether to enable shell integration and
    which shell to use. See the main configuration documentation for
    supported values.

  * `--working-directory=<directory>`: The working directory to pass to Ghostty.

  * `--title`: A title that will override the title of the first surface in
    the new window. The title override may be edited or removed later.

  * `-e`: Any arguments after this will be interpreted as a command to
    execute inside the first surface of the new window instead of the
    default command.

Available since: 1.2.0"########;
const ACTION_NEW_TAB: &str = r########"The `new-tab` will use native platform IPC to open up a new tab in a running
instance of Ghostty.

If the `--class` flag is not set, the `new-tab` command will try and connect
to a running instance of Ghostty based on what optimizations the Ghostty
CLI was compiled with. Otherwise the `new-tab` command will try and contact
a running Ghostty instance that was configured with the same `class` as was
given on the command line.

All of the arguments after the `+new-tab` argument (except for the `--class`
and `--surface-id` flag) will be sent to the remote Ghostty instance and
will be parsed as command line flags. These flags will override certain
settings when creating the first surface in the new tab. Currently, only
`--working-directory`, `--command`, `--shell-integration=<mode>`, and
`--title` are supported. `-e` will also work as an alias for `--command`, except that if
`-e` is found on the command line all following arguments will become part
of the command and no more arguments will be parsed for configuration
settings.

If `--working-directory` is found on the command line and is a relative
path (i.e. doesn't start with `/`) it will be resolved to an absolute
path relative to the current working directory that the `ghostty +new-tab`
command is run from. `~/` prefixes will also be expanded to the user's home
directory.

If `--working-directory` is _not_ found on the command line, the working
directory that `ghostty +new-tab` is run from will be passed to Ghostty.

GTK uses an application ID to identify instances of applications. If Ghostty
is compiled with release optimizations, the default application ID will be
`com.mitchellh.ghostty`. If Ghostty is compiled with debug optimizations,
the default application ID will be `com.mitchellh.ghostty-debug`.  The
`class` configuration entry can be used to set up a custom application
ID. The class name must follow the requirements defined [in the GTK
documentation](https://docs.gtk.org/gio/type_func.Application.id_is_valid.html)
or it will be ignored and Ghostty will use the default as defined above.

On GTK, D-Bus activation must be properly configured. Ghostty does not need
to be running for this to open a new tab, making it suitable for binding
to keys in your window manager (if other methods for configuring global
shortcuts are unavailable). D-Bus will handle launching a new instance
of Ghostty if it is not already running. See the Ghostty website for
information on properly configuring D-Bus activation.

Only supported on GTK.

Flags:

  * `--class=<class>`: If set, open up a new window in a custom instance of
    Ghostty. The class must be a valid GTK application ID.

  * `--surface-id=<surface id>`: If set, specifies a Ghostty surface ID.
    This is used to identify the window that the new tab will be added to.
    If the surface ID is not specified or is `0` the currently focused
    surface will be used.

  * `--command`: The command to be executed in the first surface of the new tab.

  * `--shell-integration=<mode>`: Whether to enable shell integration and
    which shell to use. See the main configuration documentation for
    supported values.

  * `--working-directory=<directory>`: The working directory to pass to Ghostty.

  * `--title`: A title that will override the title of the first surface in
    the new tab. The title override may be edited or removed later.

  * `-e`: Any arguments after this will be interpreted as a command to
    execute inside the first surface of the new tab instead of the
    default command.

Available since: 1.4.0"########;
const ACTION_TOGGLE_QUICK_TERMINAL: &str = r########"The `+toggle-quick-terminal` command will use native platform IPC to toggle
the quick terminal in a running instance of Ghostty.

If the `--class` flag is not set, the command will try and connect to the
default running Ghostty instance. Otherwise it will contact a Ghostty
instance configured with the given `class`.

On GTK, D-Bus activation must be properly configured. Ghostty does not need
to be running, as D-Bus will handle launching a new instance if it is not
already running.

Only supported on GTK.

Flags:

  * `--class=<class>`: If set, connect to a custom instance of Ghostty.
    The class must be a valid GTK application ID.

Available since: 1.4.0"########;

const CONFIG_FONT_SIZE: &str = r########"Font size in points. This value can be a non-integer and the nearest integer
pixel size will be selected. If you have a high dpi display where 1pt = 2px
then you can get an odd numbered pixel size by specifying a half point.

For example, 13.5pt @ 2px/pt = 27px

Changing this configuration at runtime will only affect existing
terminals that have NOT manually adjusted their font size in some way
(e.g. increased or decreased the font size). Terminals that have manually
adjusted their font size will retain their manually adjusted size.
Otherwise, the font size of existing terminals will be updated on
reload.

On Linux with GTK, font size is scaled according to both display-wide and
text-specific scaling factors, which are often managed by your desktop
environment (e.g. the GNOME display scale and large text settings)."########;
const CONFIG_FONT_FAMILY: &str = r########"The font families to use.

You can generate the list of valid values using the CLI:

    ghostty +list-fonts

This configuration can be repeated multiple times to specify preferred
fallback fonts when the requested codepoint is not available in the primary
font. This is particularly useful for multiple languages, symbolic fonts,
etc.

Notes on emoji specifically: On macOS, Ghostty by default will always use
Apple Color Emoji and on Linux will always use Noto Emoji. You can
override this behavior by specifying a font family here that contains
emoji glyphs.

The specific styles (bold, italic, bold italic) do not need to be
explicitly set. If a style is not set, then the regular style (font-family)
will be searched for stylistic variants. If a stylistic variant is not
found, Ghostty will use the regular style. This prevents falling back to a
different font family just to get a style such as bold. This also applies
if you explicitly specify a font family for a style. For example, if you
set `font-family-bold = FooBar` and "FooBar" cannot be found, Ghostty will
use whatever font is set for `font-family` for the bold style.

Finally, some styles may be synthesized if they are not supported.
For example, if a font does not have an italic style and no alternative
italic font is specified, Ghostty will synthesize an italic style by
applying a slant to the regular style. If you want to disable these
synthesized styles then you can use the `font-style` configurations
as documented below.

You can disable styles completely by using the `font-style` set of
configurations. See the documentation for `font-style` for more information.

If you want to overwrite a previous set value rather than append a fallback,
specify the value as `""` (empty string) to reset the list and then set the
new values. For example:

    font-family = ""
    font-family = "My Favorite Font"

Setting any of these as CLI arguments will automatically clear the
values set in configuration files so you don't need to specify
`--font-family=""` before setting a new value. You only need to specify
this within config files if you want to clear previously set values in
configuration files or on the CLI if you want to clear values set on the
CLI."########;
const CONFIG_FONT_STYLE: &str = r########"The named font style to use for each of the requested terminal font styles.
This looks up the style based on the font style string advertised by the
font itself. For example, "Iosevka Heavy" has a style of "Heavy".

You can also use these fields to completely disable a font style. If you set
the value of the configuration below to literal `false` then that font style
will be disabled. If the running program in the terminal requests a disabled
font style, the regular font style will be used instead.

These are only valid if its corresponding font-family is also specified. If
no font-family is specified, then the font-style is ignored unless you're
disabling the font style."########;
const CONFIG_FOREGROUND: &str = r########"Foreground color for the window.
Specified as either hex (`#RRGGBB` or `RRGGBB`) or a named X11 color."########;
const CONFIG_BACKGROUND: &str = r########"Background color for the window.
Specified as either hex (`#RRGGBB` or `RRGGBB`) or a named X11 color."########;
const CONFIG_CURSOR_STYLE: &str = r########"The style of the cursor. This sets the default style. A running program can
still request an explicit cursor style using escape sequences (such as `CSI
q`). Shell configurations will often request specific cursor styles.

Note that shell integration will automatically set the cursor to a bar at
a prompt, regardless of this configuration. You can disable that behavior
by specifying `shell-integration-features = no-cursor` or disabling shell
integration entirely.

Valid values are:

  * `block`
  * `bar`
  * `underline`
  * `block_hollow`"########;
const CONFIG_SHELL_INTEGRATION: &str = r########"Whether to enable shell integration auto-injection or not. Shell integration
greatly enhances the terminal experience by enabling a number of features:

  * Working directory reporting so new tabs, splits inherit the
    previous terminal's working directory.

  * Prompt marking that enables the "jump_to_prompt" keybinding.

  * If you're sitting at a prompt, closing a terminal will not ask
    for confirmation.

  * Resizing the window with a complex prompt usually paints much
    better.

Allowable values are:

  * `none` - Do not do any automatic injection. You can still manually
    configure your shell to enable the integration.

  * `detect` - Detect the shell based on the filename.

  * `bash`, `elvish`, `fish`, `nushell`, `zsh` - Use this specific shell injection scheme.

The default value is `detect`."########;
const CONFIG_SCROLLBACK_LIMIT: &str = r########"The size of the scrollback buffer in bytes. This also includes the active
screen. No matter what this is set to, enough memory will always be
allocated for the visible screen and anything leftover is the limit for
the scrollback.

When this limit is reached, the oldest lines are removed from the
scrollback.

Scrollback is stored in memory and allocated lazily up to this limit, so
setting a very large limit does not immediately consume that amount of
memory. On supported systems with scrollback compression enabled, Ghostty
attempts to compress fully historical pages which are not currently visible
while the terminal is idle. This can reduce physical memory usage, depending
on the contents of the scrollback.

This limit always measures the uncompressed logical size of the terminal
pages. Compression does not allow Ghostty to retain more history than the
configured limit. Accessing compressed history restores it transparently
and may increase the terminal's physical memory usage again.

This size is per terminal surface, not for the entire application.

A separate maximum can be set with `scrollback-limit-lines`; if both limits
are set, then the first one reached will determine when scrollback is
removed.

The default is 50 MB. Set this to `unlimited` to remove the byte limit.

This can be changed at runtime but will only affect new terminal surfaces."########;

const KEYBIND_COPY_TO_CLIPBOARD: &str = r########"Copy the selected text to the clipboard.

Valid values:

  - `plain`

    Copy the selection as plain text only.

  - `vt`

    Copy the selection as plain text, preserving terminal escape
    sequences (such as colors and styles).

  - `html`

    Copy the selection as HTML, preserving colors and styles as
    HTML markup.

  - `mixed` (default)

    Place multiple representations on the clipboard at once
    (e.g. plain text and HTML), each tagged with its content type
    so the receiving OS or application can pick the most appropriate
    representation when pasting."########;
const KEYBIND_PASTE_FROM_CLIPBOARD: &str = r########"Paste the contents of the default clipboard."########;
const KEYBIND_NEW_WINDOW: &str = r########"Open a new window.

If the application isn't currently focused,
this will bring it to the front."########;
const KEYBIND_NEW_TAB: &str = r########"Open a new tab."########;
const KEYBIND_CLOSE_SURFACE: &str = r########"Close the current "surface", whether that is a window, tab, split, etc.

This might trigger a close confirmation popup, depending on the value
of the `confirm-close-surface` configuration setting."########;
const KEYBIND_GOTO_SPLIT: &str = r########"Focus on a split either in the specified direction (`right`, `down`,
`left` and `up`), or in the adjacent split in the order of creation
(`previous` and `next`)."########;

/// Generated action help, keyed by the upstream `@tagName` (hyphenated).
pub fn action_help(name: &str) -> &'static str {
    match name {
        "version" => ACTION_VERSION,
        "help" => ACTION_HELP,
        "list-fonts" => ACTION_LIST_FONTS,
        "list-keybinds" => ACTION_LIST_KEYBINDS,
        "list-themes" => ACTION_LIST_THEMES,
        "list-colors" => ACTION_LIST_COLORS,
        "list-actions" => ACTION_LIST_ACTIONS,
        "ssh" => ACTION_SSH,
        "ssh-cache" => ACTION_SSH_CACHE,
        "edit-config" => ACTION_EDIT_CONFIG,
        "show-config" => ACTION_SHOW_CONFIG,
        "explain-config" => ACTION_EXPLAIN_CONFIG,
        "validate-config" => ACTION_VALIDATE_CONFIG,
        "show-face" => ACTION_SHOW_FACE,
        "crash-report" => ACTION_CRASH_REPORT,
        "boo" => ACTION_BOO,
        "new-window" => ACTION_NEW_WINDOW,
        "new-tab" => ACTION_NEW_TAB,
        "toggle-quick-terminal" => ACTION_TOGGLE_QUICK_TERMINAL,
        _ => "",
    }
}

/// Generated config option help, keyed by the upstream config key tag.
pub fn config_help(name: &str) -> Option<&'static str> {
    Some(match name {
        "font-size" => CONFIG_FONT_SIZE,
        "font-family" => CONFIG_FONT_FAMILY,
        "font-style" => CONFIG_FONT_STYLE,
        "foreground" => CONFIG_FOREGROUND,
        "background" => CONFIG_BACKGROUND,
        "cursor-style" => CONFIG_CURSOR_STYLE,
        "shell-integration" => CONFIG_SHELL_INTEGRATION,
        "scrollback-limit" => CONFIG_SCROLLBACK_LIMIT,
        _ => return None,
    })
}

/// Generated keybind action help, keyed by the upstream `KeybindAction` tag.
pub fn keybind_help(name: &str) -> Option<&'static str> {
    Some(match name {
        "copy_to_clipboard" => KEYBIND_COPY_TO_CLIPBOARD,
        "paste_from_clipboard" => KEYBIND_PASTE_FROM_CLIPBOARD,
        "new_window" => KEYBIND_NEW_WINDOW,
        "new_tab" => KEYBIND_NEW_TAB,
        "close_surface" => KEYBIND_CLOSE_SURFACE,
        "goto_split" => KEYBIND_GOTO_SPLIT,
        _ => return None,
    })
}

/// All CLI action names in upstream declaration order (used by `+help`).
pub const ACTION_NAMES: &[&str] = &[
    "version",
    "help",
    "list-fonts",
    "list-keybinds",
    "list-themes",
    "list-colors",
    "list-actions",
    "ssh",
    "ssh-cache",
    "edit-config",
    "show-config",
    "explain-config",
    "validate-config",
    "show-face",
    "crash-report",
    "boo",
    "new-window",
    "new-tab",
    "toggle-quick-terminal",
];

/// Keep the Action type referenced so the generated table stays in sync
/// with the enum the compiler checks at the call site.
pub fn action_name(action: Action) -> &'static str {
    action.as_str()
}
