# Start with a native Rust desktop window

Use GPUI Kit for the first desktop window. It draws directly on the
desktop, provides keyboard controls and accessibility information, and
can open the system file picker. The window follows the system theme
until someone switches it. The header uses the name Skiet in Geist Pixel Square.
Keep the folded symbol for the app icon. Use the system font for
controls and file names.

Keep the desktop package in `apps/desktop`. Cargo manages the packages
together in one workspace. Keep file selection separate from drawing the
window so it can be tested with real paths. Check file information in
the background and draw only the rows in view. Removing a row changes
the selection and leaves the file alone.

A web view would add a browser runtime. Slint is another native option
with a separate language for the interface. Revisit this choice if
keyboard access, screen readers, graphics support or resource use fall
short on a supported system. In particular, check the oldest supported
macOS version on real hardware.

File selection belongs to the desktop. The transfer engine must be
able to keep working if the window closes or crashes. The network
protocol and engine storage remain separate decisions.
