# src/display/badge: the unread count on Picacho's app icon, and its
# setting (Settings → General).

badge-setting = Unread count on app icon

badge-caption-dock = Shows how much unread inbox mail there is on Picacho's Dock icon.

badge-caption-taskbar = Shows how much unread inbox mail there is on Picacho's taskbar button.

badge-caption-home-screen = Shows how much unread inbox mail there is on Picacho's Home Screen icon.

badge-caption-launcher = Shows how much unread inbox mail there is on Picacho's icon, in docks and task managers that show counts.

# What screen readers say of the count on Windows' taskbar button.
badge-unread =
    { $count ->
        [one] { $count } unread message
       *[other] { $count } unread messages
    }
