import QtQuick
import Mosaic.Controls

// MENSAGENS / conversas: one entry per contact, newest first.
Page {
    id: page

    property var messaging
    readonly property var threads: messaging ? JSON.parse(messaging.threadsJson) : []
    property string pendingDelete: ""

    function when(t) {
        const d = new Date(t * 1000), now = new Date()
        if (d.toDateString() === now.toDateString()) return Qt.formatTime(d, "HH:mm")
        if (now - d < 6 * 86400 * 1000) return d.toLocaleDateString(Qt.locale(), "ddd")
        return Qt.formatDate(d, "dd/MM")
    }
    function openThread(number) {
        page.stack.push(Qt.resolvedUrl("ConversationPage.qml"), { messaging: page.messaging, number: number })
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Mensagens"; textStyle: "title" }
    Label {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        text: "conversas"
        textStyle: "huge"
    }

    Label {
        visible: page.threads.length === 0
        x: Theme.pageMargin
        anchors.top: header.bottom
        anchors.topMargin: Theme.margin
        text: "Nenhuma conversa ainda."
        textStyle: "subtle"
    }

    ListView {
        id: list
        anchors { top: header.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: 64.8 }
        clip: true
        model: page.threads
        spacing: 6
        delegate: Tilt {
            id: row
            required property var modelData
            width: ListView.view.width
            height: col.height + 12
            onClicked: page.openThread(modelData.number)
            onPressAndHold: { page.pendingDelete = modelData.number; confirm.show() }

            Column {
                id: col
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2 - 50
                Text {
                    width: parent.width
                    text: row.modelData.name || row.modelData.number
                    elide: Text.ElideRight
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMediumLarge
                }
                Text {
                    width: parent.width
                    text: (row.modelData.last_outgoing ? "Você: " : "") + row.modelData.last_text
                    maximumLineCount: 2
                    wrapMode: Text.Wrap
                    elide: Text.ElideRight
                    color: row.modelData.unread > 0 ? Theme.accent : Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
            }
            Text {
                anchors.right: parent.right
                anchors.rightMargin: Theme.pageMargin
                y: 8
                text: page.when(row.modelData.time)
                color: Theme.subtle
                font.family: Theme.fontFamily
                font.pixelSize: 13
            }
        }
    }

    AppBar {
        buttons: [ AppBarButton { icon: "add"; text: "nova"; onClicked: page.openThread("") } ]
    }

    MessageBox {
        id: confirm
        title: "Excluir conversa?"
        message: "Todas as mensagens com " + page.pendingDelete + " serão excluídas deste telefone."
        buttons: ["excluir", "cancelar"]
        onClosed: (i) => { if (i === 0) page.messaging.deleteThread(page.pendingDelete) }
    }
}
