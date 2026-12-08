import QtQuick
import Mosaic.Controls

// The emoji panel over the app bar (the app bar's "emoji" button): a row of
// kinds on top, the emoji of the chosen kind below; a tap adds one to the
// message.
Rectangle {
    id: panel

    signal picked(string emoji)

    property int kind: 0
    readonly property var kinds: [
        { name: "carinhas", emoji: ["😀", "😂", "🙂", "😉", "😊", "😍", "😘", "😎", "🤔", "😐", "😴", "😢", "😭", "😡", "😱", "🤗", "🙄", "😅"] },
        { name: "gestos", emoji: ["👍", "👎", "👏", "🙏", "👌", "✌️", "🤞", "👋", "💪", "🤝", "👊", "☝️", "🙌", "🤙", "✋", "👉"] },
        { name: "corações", emoji: ["❤️", "🧡", "💛", "💚", "💙", "💜", "🖤", "💔", "💕", "💖", "💘", "💯", "⭐", "✨", "🔥", "🎉"] },
        { name: "coisas", emoji: ["☕", "🍕", "🍺", "🎂", "⚽", "🎵", "📷", "📱", "💻", "🚗", "✈️", "🏠", "⏰", "🎁", "📅", "💡"] },
        { name: "natureza", emoji: ["🌞", "🌙", "⛅", "🌧️", "❄️", "🌈", "🌸", "🌳", "🍀", "🐶", "🐱", "🐦", "🐟", "🦋", "🌊", "🍎"] },
    ]

    color: Theme.chrome
    height: tabs.height + grid.height + Theme.margin * 2

    Row {
        id: tabs
        x: Theme.margin
        y: Theme.margin
        spacing: Theme.margin * 1.5
        Repeater {
            model: panel.kinds
            delegate: Tilt {
                id: tab
                required property var modelData
                required property int index
                width: tabLabel.implicitWidth
                height: 36
                Accessible.name: modelData.name
                onClicked: panel.kind = index
                Label {
                    id: tabLabel
                    anchors.verticalCenter: parent.verticalCenter
                    text: tab.modelData.name
                    color: panel.kind === tab.index ? Theme.accent : Theme.subtle
                }
            }
        }
    }

    Grid {
        id: grid
        anchors.top: tabs.bottom
        anchors.topMargin: Theme.margin / 2
        x: Theme.margin
        columns: 8
        readonly property real cell: (panel.width - Theme.margin * 2) / columns
        Repeater {
            model: panel.kinds[panel.kind].emoji
            delegate: Tilt {
                id: cell
                required property string modelData
                required property int index
                objectName: "emoji-" + index
                width: grid.cell
                height: grid.cell
                Accessible.name: modelData
                onClicked: panel.picked(modelData)
                Text {
                    anchors.centerIn: parent
                    text: cell.modelData
                    font.pixelSize: grid.cell * 0.55
                }
            }
        }
    }
}
