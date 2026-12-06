# Desktop alerts

When an agent needs attention or finishes while the Herdr window is inactive, Herdr posts a system notification as well as its usual in-app toast. Clicking the notification brings Herdr forward and focuses the agent, if its terminal still exists.

Desktop notifications are on by default. Turn them off in **Settings > Alerts** or set `"desktop_notifications": false` in `settings.json`. Changes apply without a restart. In-app toasts and sounds are independent of this setting.

The notification uses the agent's icon from `programs.json`, its reported session title, and its message and kind when available. Otherwise it uses the terminal title or tab name and a general attention or finished message. Herdr does not read terminal content for these alerts. Whitespace is collapsed and long reported fields are shortened. Icons are cached as PNGs in `notification-icons/` in the app home. If an icon cannot be prepared, the notification still appears.

Delivery and image placement depend on system notification permissions and the desktop environment. On macOS, the agent icon is an attachment alongside Herdr's app icon. Notifications require a bundled app; a bare development binary cannot post them.
