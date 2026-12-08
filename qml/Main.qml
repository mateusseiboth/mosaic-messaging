import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Messaging

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Mensagens"

    Messaging { id: messaging }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: {
            push(Qt.resolvedUrl("ThreadsPage.qml"), { messaging: messaging })
            // `mosaic-messaging --to <number>` (from People): straight to that conversation.
            const args = Qt.application.arguments
            const i = args.indexOf("--to")
            if (i >= 0 && i + 1 < args.length)
                push(Qt.resolvedUrl("ConversationPage.qml"), { messaging: messaging, number: args[i + 1] })
        }
    }

    // Development: `--screenshots=<dir>` saves threads, a conversation and a new message.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const steps = [
                () => save("threads"),
                () => stack.push(Qt.resolvedUrl("ConversationPage.qml"), { messaging: messaging, number: "Ana" }),
                () => save("conversation"),
                () => stack.currentItem.toggleEmoji(),
                () => save("emoji"),
                () => { stack.pop(); stack.push(Qt.resolvedUrl("ConversationPage.qml"), { messaging: messaging, number: "" }) },
                () => save("new"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
