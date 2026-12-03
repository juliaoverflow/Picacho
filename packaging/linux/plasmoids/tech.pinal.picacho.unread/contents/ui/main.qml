import QtQuick
import QtQuick.Layouts
import QtCore
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

// Picacho's Unread Mail widget: how much unread inbox mail there is (in All
// Inboxes, the workspace's, or one account), the newest unread message, and
// Compose. In a panel or the system tray it is Picacho's icon with the
// count on it, and its popup is the widget; on the desktop, the widget.
// As the Windows and phone widgets, it reads the snapshot Picacho writes
// (widget-snapshot.json, src/manage/widgets.rs) and opens picacho:// links.
PlasmoidItem {
    id: root

    property var snapshot: null

    // The widget's words in the language Picacho shows (the snapshot's
    // labels, which Picacho writes in it), else in English. %1 and %2
    // stand for a and b.
    function word(name, english, a, b) {
        var labels = root.snapshot && root.snapshot.labels;
        var text = (labels && labels[name]) || english;
        return text.replace("%1", function () { return a; }).replace("%2", function () { return b; });
    }

    // The account shown: the one chosen while the snapshot still lists it,
    // else "" (All Inboxes). A widget set to a removed account shows All
    // Inboxes until set again.
    property string scope: Plasmoid.configuration.accountId || ""
    property int unreadCount: 0
    property string accountLabel: word("all-inboxes", "All Inboxes")
    property bool hasMultipleAccounts: false
    property bool hasAccounts: false
    property var latest: null
    property color accentColor: Kirigami.Theme.highlightColor
    property var execSource: null
    // The snapshot file's modification time (to the nanosecond) and size
    // when last read: unchanged, it isn't read (nor parsed) again.
    property string snapshotStamp: ""
    // `picacho --widget-json` was asked for a snapshot already (see
    // refreshSnapshot): not again until a Refresh.
    property bool askedPicacho: false

    readonly property bool inPanel: Plasmoid.formFactor === PlasmaCore.Types.Horizontal
        || Plasmoid.formFactor === PlasmaCore.Types.Vertical

    preferredRepresentation: inPanel ? compactRepresentation : fullRepresentation

    Plasmoid.icon: unreadCount > 0 ? "mail-unread-new" : "mail-read"
    // In the system tray, "Shown when relevant": out of sight while nothing
    // is unread, if so set.
    Plasmoid.status: (root.snapshot && root.unreadCount === 0 && Plasmoid.configuration.hideWhenRead)
        ? PlasmaCore.Types.PassiveStatus
        : PlasmaCore.Types.ActiveStatus
    toolTipMainText: root.accountLabel
    toolTipSubText: root.subtitle()

    // Qt doesn't let QML's XMLHttpRequest read local files (unless
    // QML_XHR_ALLOW_FILE_READ is set), so the snapshot is read through
    // Plasma's executable engine instead.
    function snapshotPath() {
        var base = StandardPaths.writableLocation(StandardPaths.GenericDataLocation).toString();
        if (base.startsWith("file://")) base = decodeURIComponent(base.substring(7));
        return base + "/picacho/widget-snapshot.json";
    }

    // Where Picacho installed as a Flatpak writes it: its data folder is
    // inside the sandbox's own.
    function flatpakSnapshotPath() {
        var home = StandardPaths.writableLocation(StandardPaths.HomeLocation).toString();
        if (home.startsWith("file://")) home = decodeURIComponent(home.substring(7));
        return home + "/.var/app/tech.pinal.picacho/data/picacho/widget-snapshot.json";
    }

    function shellQuote(s) {
        return "'" + s.replace(/'/g, "'\\''") + "'";
    }

    function rgb24ToColor(n) {
        return Qt.rgba(((n >> 16) & 255) / 255.0, ((n >> 8) & 255) / 255.0, (n & 255) / 255.0, 1.0);
    }

    function isDarkTheme() {
        var bg = Kirigami.Theme.backgroundColor;
        return (0.299 * bg.r + 0.587 * bg.g + 0.114 * bg.b) < 0.5;
    }

    function badgeText(n) {
        return n > 999 ? "999+" : String(n);
    }

    function formatShortDate(epochSec) {
        if (!epochSec) return "";
        var d = new Date(epochSec * 1000);
        var now = new Date();
        if (d.toDateString() === now.toDateString()) {
            return Qt.formatTime(d, Qt.locale().timeFormat(Locale.ShortFormat));
        }
        var diffDays = (now.getTime() - d.getTime()) / 86400000;
        if (diffDays >= 0 && diffDays < 6) {
            return Qt.formatDate(d, "ddd");
        }
        if (d.getFullYear() === now.getFullYear()) {
            return Qt.formatDate(d, "MMM d");
        }
        return Qt.formatDate(d, "MMM d, yyyy");
    }

    // Under the count: Picacho's words for it (by the language's plural
    // rules, `unread:<count>`), else English's.
    function subtitle() {
        if (!root.snapshot) return "";
        if (!root.hasAccounts) return word("open-to-add-account", "Open Picacho to add an account");
        if (root.unreadCount === 0) return word("all-caught-up", "All caught up");
        var labels = root.snapshot.labels;
        var counted = labels && labels["unread:" + root.unreadCount];
        if (counted) return counted;
        return root.unreadCount === 1 ? "unread message" : "unread messages";
    }

    function link(view, account) {
        return account
            ? ("picacho://widget/" + view + "?account=" + encodeURIComponent(account))
            : ("picacho://widget/" + view);
    }

    function openInbox() {
        Qt.openUrlExternally(link("inbox", root.scope));
    }

    function openCompose() {
        Qt.openUrlExternally(link("compose", root.scope));
    }

    function openLatest() {
        if (!root.latest) {
            root.openInbox();
            return;
        }
        Qt.openUrlExternally("picacho://widget/message?account="
            + encodeURIComponent(root.latest.account_id)
            + "&id=" + encodeURIComponent(root.latest.id));
    }

    function account(id) {
        var accs = (root.snapshot && root.snapshot.accounts) || [];
        for (var i = 0; i < accs.length; i++) {
            if (accs[i].id === id) return accs[i];
        }
        return null;
    }

    // Whether All Inboxes takes in account `id`: the workspace on shows it
    // (an account the snapshot doesn't list is taken in).
    function shown(id) {
        var a = root.account(id);
        return !a || a.shown !== false;
    }

    // The scope's name: the account's, else the workspace's, else the only
    // account's, else All Inboxes.
    function scopeLabel(scope) {
        var a = scope ? root.account(scope) : null;
        if (a) return a.name || a.email || word("inbox", "Inbox");
        if (root.snapshot && root.snapshot.workspace) return root.snapshot.workspace;
        var accs = (root.snapshot && root.snapshot.accounts) || [];
        var only = null;
        for (var i = 0; i < accs.length; i++) {
            if (accs[i].shown === false) continue;
            if (only) return word("all-inboxes", "All Inboxes");
            only = accs[i];
        }
        return only ? (only.name || only.email || word("inbox", "Inbox")) : word("all-inboxes", "All Inboxes");
    }

    // The account the name at the top moves to: All Inboxes, then each
    // account in Picacho's order, then All Inboxes again.
    function nextAccount() {
        var accs = (root.snapshot && root.snapshot.accounts) || [];
        if (accs.length <= 1) return "";
        var index = -1;
        for (var i = 0; i < accs.length; i++) {
            if (accs[i].id === root.scope) {
                index = i;
                break;
            }
        }
        return index + 1 < accs.length ? accs[index + 1].id : "";
    }

    function applySnapshot() {
        var snap = root.snapshot;
        if (!snap) return;
        accentColor = rgb24ToColor(isDarkTheme() ? (snap.accent_dark || 0x86cfaa) : (snap.accent_light || 0x246846));
        var accs = snap.accounts || [];
        var chosen = Plasmoid.configuration.accountId || "";
        var s = (chosen && root.account(chosen)) ? chosen : "";
        var count = 0;
        if (s) {
            count = root.account(s).unread || 0;
        } else {
            count = snap.total_unread || 0;
        }
        // The newest unread message in the scope (the snapshot lists the
        // newest first, and keeps each account's newest unread however old).
        var newest = null;
        var msgs = snap.messages || [];
        for (var j = 0; j < msgs.length; j++) {
            var m = msgs[j];
            if (!m.unread) continue;
            if (s ? m.account_id !== s : !root.shown(m.account_id)) continue;
            newest = m;
            break;
        }
        root.scope = s;
        root.unreadCount = Math.max(0, count);
        root.accountLabel = root.scopeLabel(s);
        root.hasAccounts = accs.length > 0;
        root.hasMultipleAccounts = accs.length > 1;
        root.latest = count > 0 ? newest : null;
    }

    // Reads widget-snapshot.json (written by Picacho whenever its mail
    // changes), or has Picacho build it when it isn't there yet.
    function refreshSnapshot() {
        try {
            if (!execSource) {
                execSource = Qt.createQmlObject(
                    'import org.kde.plasma.plasma5support as P5; P5.DataSource { engine: "executable" }',
                    root,
                    "picachoUnreadExec"
                );
                execSource.newData.connect(function(sourceName, data) {
                    execSource.disconnectSource(sourceName);
                    if (data && data.stdout) {
                        // The file's stamp, then its text if it changed (or
                        // what `picacho --widget-json` says, with no file).
                        var out = data.stdout;
                        var cut = out.indexOf("\n");
                        var stamp = cut < 0 ? out : out.substring(0, cut);
                        var text = cut < 0 ? "" : out.substring(cut + 1);
                        if (text.trim().length > 0) {
                            try {
                                var snap = JSON.parse(text);
                                if (snap && typeof snap === "object") {
                                    root.snapshot = snap;
                                    root.applySnapshot();
                                    root.snapshotStamp = stamp;
                                }
                            } catch (e) {}
                        }
                    }
                });
            }
            // Picacho is asked once (it may not be there, or have nothing
            // to show yet), not again at every tick; a Refresh asks again.
            var asking = !root.snapshot && !root.askedPicacho;
            execSource.connectSource(
                // The file Picacho keeps, as installed or as a Flatpak (at
                // most 8 MiB of it: a snapshot is a few hundred KiB at
                // most); Picacho itself is asked only while there is neither
                // and nothing has been shown yet.
                "f=" + shellQuote(snapshotPath()) + "; [ -r \"$f\" ] || f=" + shellQuote(flatpakSnapshotPath()) + "; "
                + "if [ -r \"$f\" ]; then s=$(stat -c '%y %s' \"$f\" 2>/dev/null); echo \"$s\"; "
                + "[ \"$s\" = " + shellQuote(root.snapshotStamp) + " ] || head -c 8388608 \"$f\" 2>/dev/null; "
                + (root.snapshot || root.askedPicacho ? "" : "else echo; picacho --widget-json 2>/dev/null; ")
                + "fi"
            );
            if (asking) root.askedPicacho = true;
        } catch (e) {}
    }

    Connections {
        target: Plasmoid.configuration
        function onAccountIdChanged() { root.applySnapshot(); }
    }

    onExpandedChanged: {
        if (root.expanded) root.refreshSnapshot();
    }

    Timer {
        interval: 15000
        running: true
        repeat: true
        onTriggered: root.refreshSnapshot()
    }

    Component.onCompleted: refreshSnapshot()

    compactRepresentation: MouseArea {
        id: compact
        Layout.minimumWidth: root.inPanel && Plasmoid.formFactor === PlasmaCore.Types.Vertical
            ? -1 : Kirigami.Units.iconSizes.small
        Layout.minimumHeight: Kirigami.Units.iconSizes.small
        acceptedButtons: Qt.LeftButton | Qt.MiddleButton
        hoverEnabled: true
        // Middle click opens the inbox; a click shows the widget.
        onClicked: function(mouse) {
            if (mouse.button === Qt.MiddleButton) {
                root.openInbox();
            } else {
                root.expanded = !root.expanded;
            }
        }

        Kirigami.Icon {
            id: compactIcon
            anchors.fill: parent
            source: "tech.pinal.picacho"
            fallback: root.unreadCount > 0 ? "mail-unread-new" : "mail-read"
            active: compact.containsMouse
        }

        // The count, in the accent color, at the icon's corner.
        Rectangle {
            visible: root.unreadCount > 0
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            height: Math.max(Kirigami.Units.iconSizes.small * 0.75, Math.round(compactIcon.height * 0.45))
            width: Math.min(parent.width, Math.max(height, compactBadge.implicitWidth + height * 0.5))
            radius: height / 2
            color: root.accentColor
            PlasmaComponents.Label {
                id: compactBadge
                anchors.centerIn: parent
                textFormat: Text.PlainText
                text: root.badgeText(root.unreadCount)
                font.pixelSize: Math.max(8, Math.round(parent.height * 0.66))
                font.bold: true
                color: root.isDarkTheme() ? "#13291e" : "#ffffff"
            }
        }
    }

    fullRepresentation: Item {
        Layout.minimumWidth: Kirigami.Units.gridUnit * 10
        Layout.minimumHeight: Kirigami.Units.gridUnit * 8
        Layout.preferredWidth: Kirigami.Units.gridUnit * 14
        Layout.preferredHeight: Kirigami.Units.gridUnit * 12

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Kirigami.Units.smallSpacing * 2
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                // The account shown; with several, each click moves to the
                // next (All Inboxes, then each account).
                MouseArea {
                    id: accountChip
                    Layout.fillWidth: true
                    implicitHeight: accountRow.implicitHeight
                    enabled: root.hasMultipleAccounts
                    hoverEnabled: true
                    cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onClicked: Plasmoid.configuration.accountId = root.nextAccount()

                    RowLayout {
                        id: accountRow
                        anchors.fill: parent
                        spacing: 4
                        PlasmaComponents.Label {
                            Layout.fillWidth: true
                            textFormat: Text.PlainText
                            text: root.accountLabel
                            elide: Text.ElideRight
                            font.pixelSize: Kirigami.Theme.smallFont.pixelSize
                            color: root.hasMultipleAccounts ? root.accentColor : Kirigami.Theme.textColor
                            opacity: root.hasMultipleAccounts ? 1.0 : 0.7
                        }
                        Kirigami.Icon {
                            visible: root.hasMultipleAccounts
                            source: "arrow-right"
                            implicitWidth: Kirigami.Units.iconSizes.small
                            implicitHeight: Kirigami.Units.iconSizes.small
                            opacity: accountChip.containsMouse ? 1.0 : 0.6
                        }
                    }
                }

                PlasmaComponents.ToolButton {
                    icon.name: "view-refresh"
                    display: PlasmaComponents.AbstractButton.IconOnly
                    onClicked: {
                        root.askedPicacho = false;
                        root.snapshotStamp = "";
                        root.refreshSnapshot();
                    }
                    PlasmaComponents.ToolTip.text: word("refresh", "Refresh")
                    PlasmaComponents.ToolTip.visible: hovered
                }
            }

            // The count, larger, and what it counts; opens the inbox.
            MouseArea {
                Layout.fillWidth: true
                implicitHeight: countColumn.implicitHeight
                cursorShape: Qt.PointingHandCursor
                onClicked: root.openInbox()

                ColumnLayout {
                    id: countColumn
                    anchors.left: parent.left
                    anchors.right: parent.right
                    spacing: 0
                    PlasmaComponents.Label {
                        textFormat: Text.PlainText
                        text: root.badgeText(root.unreadCount)
                        font.pixelSize: Kirigami.Units.gridUnit * 2.4
                        font.bold: true
                        color: root.unreadCount > 0 ? root.accentColor : Kirigami.Theme.textColor
                    }
                    PlasmaComponents.Label {
                        Layout.fillWidth: true
                        textFormat: Text.PlainText
                        text: root.subtitle()
                        elide: Text.ElideRight
                        opacity: 0.7
                    }
                }
            }

            Kirigami.Separator {
                Layout.fillWidth: true
                visible: !!root.latest
            }

            // The newest unread message; opens it.
            MouseArea {
                id: latestArea
                Layout.fillWidth: true
                visible: !!root.latest
                implicitHeight: latestColumn.implicitHeight + Kirigami.Units.smallSpacing * 2
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.openLatest()

                Rectangle {
                    anchors.fill: parent
                    radius: 6
                    color: Kirigami.Theme.hoverColor
                    opacity: latestArea.containsMouse ? 0.16 : 0
                }

                ColumnLayout {
                    id: latestColumn
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    anchors.margins: Kirigami.Units.smallSpacing
                    spacing: 1
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 4
                        PlasmaComponents.Label {
                            Layout.fillWidth: true
                            textFormat: Text.PlainText
                            text: (root.latest && root.latest.sender) || word("unknown-sender", "(Unknown sender)")
                            font.bold: true
                            elide: Text.ElideRight
                        }
                        PlasmaComponents.Label {
                            textFormat: Text.PlainText
                            text: root.latest ? root.formatShortDate(root.latest.date) : ""
                            font.pixelSize: Kirigami.Theme.smallFont.pixelSize
                            opacity: 0.65
                        }
                    }
                    PlasmaComponents.Label {
                        Layout.fillWidth: true
                        textFormat: Text.PlainText
                        text: (root.latest && root.latest.subject) || word("no-subject", "(No subject)")
                        elide: Text.ElideRight
                        opacity: 0.8
                    }
                }
            }

            Item { Layout.fillHeight: true }

            PlasmaComponents.Button {
                Layout.alignment: Qt.AlignLeft
                icon.name: "mail-message-new"
                text: word("compose", "Compose")
                onClicked: root.openCompose()
            }
        }
    }
}
