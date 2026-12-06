# Desktop alerts

When an agent needs attention or finishes while the Herdr window is inactive, Herdr posts a system notification as well as its usual in-app toast. Clicking the notification brings Herdr forward and focuses the agent, if its terminal still exists.

Desktop notifications are on by default. Turn them off in **Settings > Alerts** or set `"desktop_notifications": false` in `settings.json`. Changes apply without a restart. In-app toasts and sounds are independent of this setting.

## Command completion

While a foreground command runs, right-click its pane and select **Notify when finished**. The pane must receive the start of the command through live shell integration output. Herdr posts one notification when the command succeeds or fails, even if Herdr is active. Click it to bring Herdr forward and focus the pane. The feature works with stock herdr-core 0.1.22.

The notification title pairs the current workspace name with the short command name, such as **Builds | cargo**. The workspace name matches the space name shown in Herdr. The command name comes from the foreground program when you queue it. The title omits command arguments. When the program name is unavailable, Herdr uses the pane's custom name, its live terminal title, or a named tab. The default command label is **Terminal command**.

Enable shell integration before starting the command. For zsh on macOS, source `/Applications/Ghostty.app/Contents/Resources/ghostty/shell-integration/zsh/ghostty-integration` from `~/.zshrc` if your Ghostty installation uses that path. Open a new pane to load the hook. [Ghostty manual shell integration setup](https://ghostty.org/docs/features/shell-integration#manual-shell-integration-setup)

**Start a command in this pane** means Herdr has yet to receive a command start from this terminal's live output. Start the command after the pane attaches. If the stream drops or the core repaints after an output gap, Herdr cancels any pending watch for that stream.

Select **Cancel finish notification** in the same menu to cancel the pending notification. Closing the pane or turning off desktop notifications also cancels it. Watches last for the current app session.

Mods can use `run("pane.notify_on_finish", { pane, run: token })` and `run("pane.cancel_finish_notification", { pane, run: token })`. Read `active` or `queued` from `panes()[…].finish_notification` for the token. If you omit it, the command uses the active run or pending watch at the time of the call.

## Agent alerts

The notification uses the agent's icon from `programs.json`, its reported session title, and its message and kind when available. Otherwise it uses the terminal title or tab name and a general attention or finished message. Herdr does not read terminal content for these alerts. Whitespace is collapsed and long reported fields are shortened. Icons are cached as PNGs in `notification-icons/` in the app home. If an icon cannot be prepared, the notification still appears.

Delivery and image placement depend on system notification permissions and the desktop environment. On macOS, the agent icon is an attachment alongside Herdr's app icon. Notifications require a bundled app; a bare development binary cannot post them.
