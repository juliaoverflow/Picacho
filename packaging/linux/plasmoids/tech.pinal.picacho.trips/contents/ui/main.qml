import QtQuick
import QtQuick.Layouts
import QtCore
import org.kde.plasma.plasmoid
import org.kde.plasma.components as PlasmaComponents
import org.kde.kirigami as Kirigami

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
    property var trips: []
    // How many the Summary lists (for "View all"), most of them in the snapshot.
    property int totalCount: 0
    property string headerTitle: word("trips", "Trips")
    property bool showAccountLabel: false
    property color accentColor: Kirigami.Theme.highlightColor
    property var execSource: null
    // The account shown: the one chosen while the snapshot still lists it,
    // else "" (All Accounts), which its links open too.
    property string scope: Plasmoid.configuration.accountId || ""
    // The snapshot file's modification time (to the nanosecond) and size
    // when last read: unchanged, it isn't read (nor parsed) again.
    property string snapshotStamp: ""
    // `picacho --widget-json` was asked for a snapshot already (see
    // refreshSnapshot): not again until a Refresh.
    property bool askedPicacho: false

    preferredRepresentation: Plasmoid.formFactor === 2 || Plasmoid.formFactor === 3
        ? compactRepresentation
        : fullRepresentation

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

    function tripsUri() {
        var acc = root.scope;
        return acc ? ("picacho://widget/trips?account=" + encodeURIComponent(acc)) : "picacho://widget/trips";
    }

    function rgb24ToColor(n) {
        return Qt.rgba(((n >> 16) & 255) / 255.0, ((n >> 8) & 255) / 255.0, (n & 255) / 255.0, 1.0);
    }

    function isDarkTheme() {
        var bg = Kirigami.Theme.backgroundColor;
        return (0.299 * bg.r + 0.587 * bg.g + 0.114 * bg.b) < 0.5;
    }

    // A trip's days, and the account it's in when All Accounts are shown.
    function detailText(t) {
        var parts = [];
        if (t.dates) parts.push(t.dates);
        if (root.showAccountLabel && t.account_label) parts.push(t.account_label);
        return parts.join(" · ");
    }

    // Its next booking: what, when, and its gate or seat.
    function nextText(t) {
        var parts = [];
        if (t.next_title) parts.push(t.next_title);
        else if (t.next_kind) parts.push(word(t.next_kind, t.next_kind));
        if (t.next_when) parts.push(t.next_when);
        if (t.next_detail) parts.push(t.next_detail);
        return parts.join(" · ");
    }

    // Breeze's icon for a booking's kind.
    function kindIcon(kind) {
        if (kind === "train") return "train";
        if (kind === "bus") return "bus";
        if (kind === "hotel") return "go-home";
        if (kind === "car") return "car";
        return "globe";
    }

    function applySnapshot() {
        if (!snapshot) return;
        var accId = Plasmoid.configuration.accountId || "";
        var accs = snapshot.accounts || [];
        // All Accounts takes in the accounts the workspace on shows; a
        // widget set to a removed account shows All Accounts.
        var hidden = {};
        var known = false;
        for (var h = 0; h < accs.length; h++) {
            if (accs[h].shown === false) hidden[accs[h].id] = true;
            if (accs[h].id === accId) known = true;
        }
        if (!known) accId = "";
        root.scope = accId;
        root.accentColor = rgb24ToColor(isDarkTheme() ? (snapshot.accent_dark || 0x86cfaa) : (snapshot.accent_light || 0x246846));

        var title = word("trips", "Trips");
        if (accId) {
            for (var i = 0; i < accs.length; i++) {
                if (accs[i].id === accId) {
                    var label = accs[i].name || accs[i].email || "";
                    if (label) title = word("trips-of", "Trips · %1", label);
                    break;
                }
            }
        }
        root.headerTitle = title;
        root.showAccountLabel = !accId && accs.length > 1;

        // All of them: the list shows as many as fit.
        var all = snapshot.trips || [];
        var out = [];
        for (var j = 0; j < all.length; j++) {
            if (accId ? all[j].account_id !== accId : hidden[all[j].account_id]) continue;
            out.push(all[j]);
        }
        root.trips = out;
        var total = 0;
        for (var k = 0; k < accs.length; k++) {
            if (accId ? accs[k].id === accId : !hidden[accs[k].id]) total += accs[k].trips || 0;
        }
        root.totalCount = Math.max(total, out.length);
    }

    function useSnapshot(snap) {
        if (!snap) return;
        // Trips came with the snapshot's version 3.
        if ((snap.version || 1) < 3) return;
        root.snapshot = snap;
        root.applySnapshot();
    }

    // Reads widget-snapshot.json (written by Picacho whenever its mail
    // changes), or has Picacho build it when it isn't there yet.
    function refreshSnapshot() {
        try {
            if (!execSource) {
                execSource = Qt.createQmlObject(
                    'import org.kde.plasma.plasma5support as P5; P5.DataSource { engine: "executable" }',
                    root,
                    "picachoTripsExec"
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
                                root.useSnapshot(JSON.parse(text));
                                root.snapshotStamp = stamp;
                            } catch (e) {}
                        }
                    }
                });
            }
            // Picacho is asked once (it may not be there, or have nothing
            // to show yet), not again at every tick; a Refresh asks again.
            var asking = !root.snapshot && !root.askedPicacho;
            execSource.connectSource(
                // The file Picacho keeps, as installed or as a Flatpak;
                // Picacho itself is asked only while there is neither and
                // nothing has been shown yet: it was started every few
                // seconds, under Flatpak always.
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

    Timer {
        interval: 30000
        running: true
        repeat: true
        onTriggered: root.refreshSnapshot()
    }

    Component.onCompleted: refreshSnapshot()

    compactRepresentation: MouseArea {
        Layout.minimumWidth: Kirigami.Units.iconSizes.medium
        Layout.minimumHeight: Kirigami.Units.iconSizes.medium
        onClicked: root.expanded = !root.expanded
        Kirigami.Icon {
            anchors.centerIn: parent
            source: "globe"
            implicitWidth: Kirigami.Units.iconSizes.smallMedium
            implicitHeight: Kirigami.Units.iconSizes.smallMedium
        }
    }

    fullRepresentation: Item {
        Layout.minimumWidth: Kirigami.Units.gridUnit * 15
        Layout.minimumHeight: Kirigami.Units.gridUnit * 11
        Layout.preferredWidth: Kirigami.Units.gridUnit * 20
        Layout.preferredHeight: Kirigami.Units.gridUnit * 20

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Kirigami.Units.smallSpacing * 2
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: 6

                MouseArea {
                    Layout.fillWidth: true
                    implicitHeight: headerRow.implicitHeight
                    cursorShape: Qt.PointingHandCursor
                    onClicked: Qt.openUrlExternally(root.tripsUri())

                    RowLayout {
                        id: headerRow
                        anchors.fill: parent
                        spacing: 6
                        Kirigami.Icon {
                            source: "globe"
                            implicitWidth: 18
                            implicitHeight: 18
                        }
                        PlasmaComponents.Label {
                            textFormat: Text.PlainText
                            text: root.headerTitle
                            font.bold: true
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                }

                PlasmaComponents.ToolButton {
                    visible: root.totalCount > 0
                    text: word("view-all:" + root.totalCount, "View all %1", root.totalCount)
                    flat: true
                    onClicked: Qt.openUrlExternally(root.tripsUri())
                    PlasmaComponents.ToolTip.text: word("open-in-summary", "Open them in Picacho's Summary")
                    PlasmaComponents.ToolTip.visible: hovered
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

            Kirigami.Separator { Layout.fillWidth: true }

            // Measures a row (as the delegate lays one out), so the list
            // shows as many whole rows as the widget's height fits: no
            // scrolling, no scaling; "View all" has the rest.
            ColumnLayout {
                id: rowSizer
                visible: false
                spacing: 1
                PlasmaComponents.Label { text: "Trip"; font.bold: true }
                PlasmaComponents.Label { text: "Dates"; font.pixelSize: 11 }
                PlasmaComponents.Label { text: "Next"; font.pixelSize: 11 }
            }

            ListView {
                id: tripList
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                interactive: false
                readonly property real rowHeight: rowSizer.implicitHeight + 12
                readonly property int fitCount: Math.max(0, Math.floor((height + spacing) / (rowHeight + spacing)))
                spacing: 3
                model: root.trips.slice(0, fitCount)

                delegate: MouseArea {
                    id: tripArea
                    width: tripList.width
                    height: tripList.rowHeight
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (modelData.account_id && modelData.mail_id) {
                            Qt.openUrlExternally(
                                "picacho://widget/message?account="
                                + encodeURIComponent(modelData.account_id)
                                + "&id=" + encodeURIComponent(modelData.mail_id)
                            );
                        } else {
                            Qt.openUrlExternally(root.tripsUri());
                        }
                    }

                    Rectangle {
                        anchors.fill: parent
                        radius: 6
                        color: tripArea.containsMouse ? Kirigami.Theme.hoverColor : "transparent"
                        opacity: tripArea.containsMouse ? 0.16 : 0
                    }

                    RowLayout {
                        id: tripContent
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.margins: 6
                        spacing: 8

                        Kirigami.Icon {
                            source: root.kindIcon(modelData.next_kind)
                            implicitWidth: 18
                            implicitHeight: 18
                            color: root.accentColor
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 1
                            PlasmaComponents.Label {
                                textFormat: Text.PlainText
                                Layout.fillWidth: true
                                text: modelData.title || word("trip", "Trip")
                                font.bold: true
                                elide: Text.ElideRight
                            }
                            PlasmaComponents.Label {
                                textFormat: Text.PlainText
                                Layout.fillWidth: true
                                text: root.detailText(modelData)
                                font.pixelSize: 11
                                opacity: 0.68
                                elide: Text.ElideRight
                            }
                            PlasmaComponents.Label {
                                textFormat: Text.PlainText
                                Layout.fillWidth: true
                                visible: text.length > 0
                                text: root.nextText(modelData)
                                font.pixelSize: 11
                                elide: Text.ElideRight
                            }
                        }
                    }
                }

                PlasmaComponents.Label {
                    textFormat: Text.PlainText
                    anchors.centerIn: parent
                    visible: root.trips.length === 0
                    opacity: 0.65
                    text: word("no-upcoming-trips", "No upcoming trips")
                }
            }
        }
    }
}
