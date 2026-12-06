# Command completion notifications plan

Right-click a terminal pane and select **Notify when finished**. Herdr queues one desktop notification for the command already running in that pane. Click the notification to bring Herdr forward and focus the pane, even if it moved to another tab or space.

## Terms

- **Command run.** One foreground command line, including a pipeline, whose shell reports a start and exit status through OSC 133.
- **Watch.** A one-shot request for a specific run. The app keeps watches in memory.
- **Pane target.** The layout pane, terminal address, and attachment identity. Moving or renaming the pane preserves the target when the terminal stays attached.

## Implementation

1. Check stock herdr-core 0.1.22 with the installed Ghostty zsh hook. Open a normal framed `terminal.attach` stream and check that it forwards the command start and numeric exit status. Check the reset marker that begins screen replay.
2. Parse OSC 133 in each existing terminal view's output stream. Keep the active run in the view. A run starts when Herdr observes its start marker. An unmatched exit marker leaves the pane idle. A stream loss, new attachment, or repaint invalidates the active run.
3. Use the existing menu and mod commands to queue and cancel. Take the run token from the menu snapshot so a stale click cannot queue a different command. Use the existing desktop notifications setting. Clear a watch when the pane closes or the setting turns off.
4. Match completion to the exact queued token. Use the existing GPUI notification API and report success or the numeric failure status. Encode the pane target in the notification tag. On click, validate the target and call `pane.focus`.
5. Check split markers, unpaired completions, success and failure, cancellation, a stream gap, and stale menu and notification clicks. Check that a normal tab switch keeps the attached terminal eligible. Run the app suite and mod API checks. Test packaged native delivery on supported desktops.

## Commands for mods

Use `run("pane.notify_on_finish", { pane, run: token })` to queue a watch. Use `run("pane.cancel_finish_notification", { pane, run: token })` to cancel it. Read the active or queued token from `PaneInfo.finish_notification`. If the token is omitted, the command uses the run or watch at the time of the call.

Herdr learns from live output. A command that started before the pane attached is unavailable. This feature uses the stock core's attach stream and needs no core patch.
