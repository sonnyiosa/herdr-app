# Terminal address chip

The Main, Terminals, and Herdr 98 layouts show each terminal's full `hc` address in its pane title bar, including the machine prefix for remote terminals. Click the chip to copy the address. The chip shows `Copied` for two seconds, then shows the address again. Clicking it again restarts the timer. Mod panes have no terminal address chip.

The `terminal.copy_address` command copies the focused terminal's full address. It fails when no terminal is focused. Key bindings and mods can run the command without passing an address.
