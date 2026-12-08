import QtQuick
import Mosaic.Controls

// One message bubble. Received: accent, on the left, tail at the top-left.
// Sent: lighter accent, on the right, tail at the bottom-right.
Item {
    id: bubble

    property var message
    property real maxWidth: 300
    readonly property bool outgoing: message && message.outgoing
    readonly property color fill: outgoing ? Qt.lighter(Theme.accent, 1.3) : Theme.accent
    readonly property real tail: 10

    width: box.width
    height: box.height + tail

    Rectangle {
        id: box
        y: bubble.outgoing ? 0 : bubble.tail
        width: Math.min(bubble.maxWidth, Math.max(body.implicitWidth, stamp.implicitWidth) + 20)
        height: body.height + stamp.height + 16
        color: bubble.fill

        Text {
            id: body
            x: 10; y: 8
            width: box.width - 20
            text: bubble.message ? bubble.message.text : ""
            wrapMode: Text.Wrap
            // On the accent: white in both themes.
            color: "#ffffff"
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontNormal
        }
        Text {
            id: stamp
            anchors.right: parent.right
            anchors.rightMargin: 10
            anchors.top: body.bottom
            anchors.topMargin: 2
            text: {
                if (!bubble.message) return ""
                if (bubble.message.status === "sending") return "enviando…"
                if (bubble.message.status === "failed") return "falha ao enviar"
                return Qt.formatDateTime(new Date(bubble.message.time * 1000), "dd/MM, HH:mm")
            }
            color: bubble.message && bubble.message.status === "failed" ? "#ffd0d0" : "#d9ffffff"
            font.family: Theme.fontFamily
            font.pixelSize: 11
        }
    }

    // The tail: a right triangle hanging off the corner.
    Canvas {
        width: bubble.tail * 1.6
        height: bubble.tail
        x: bubble.outgoing ? box.width - width - 12 : 12
        y: bubble.outgoing ? box.height : 0
        property color c: bubble.fill
        onCChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            ctx.fillStyle = c
            ctx.beginPath()
            if (bubble.outgoing) {          // hangs below, pointing down-right
                ctx.moveTo(0, 0); ctx.lineTo(width, 0); ctx.lineTo(width, height)
            } else {                        // sits on top, pointing up-left
                ctx.moveTo(0, 0); ctx.lineTo(width, height); ctx.lineTo(0, height)
            }
            ctx.closePath()
            ctx.fill()
        }
    }
}
