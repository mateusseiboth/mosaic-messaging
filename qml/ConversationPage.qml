import QtQuick
import Mosaic.Controls

// One conversation: bubbles, newest at the bottom, and the compose box.
// With an empty `number` it's a new message and asks who to send to.
Page {
    id: page

    property var messaging
    property string number
    readonly property bool isNew: number.length === 0
    readonly property var messages: messaging && !isNew ? JSON.parse(messaging.conversationJson) : []

    Component.onCompleted: if (messaging) messaging.open(number)
    Component.onDestruction: if (messaging) messaging.open("")

    function send() {
        const to = isNew ? recipient.text.trim() : number
        if (!to || compose.text.trim().length === 0) return
        messaging.send(to, compose.text)
        compose.text = ""
        if (isNew) {
            number = to
            messaging.open(to)
        }
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label {
        id: title
        x: Theme.pageMargin
        y: Theme.margin
        width: parent.width - Theme.pageMargin * 2
        text: page.isNew ? "Nova mensagem" : page.messaging.displayName(page.number)
        textStyle: "title"
        elide: Text.ElideRight
        wrapMode: Text.NoWrap
    }

    TextBox {
        id: recipient
        visible: page.isNew
        anchors { top: title.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; margins: Theme.pageMargin }
        header: "Para"
        placeholder: "número de telefone"
        inputMethodHints: Qt.ImhDialableCharactersOnly
    }

    ListView {
        id: list
        anchors {
            top: page.isNew ? recipient.bottom : title.bottom
            topMargin: Theme.margin
            left: parent.left; right: parent.right
            bottom: compose.top; bottomMargin: Theme.margin
        }
        clip: true
        spacing: 8
        verticalLayoutDirection: ListView.BottomToTop
        model: page.messages.slice().reverse()
        delegate: Item {
            required property var modelData
            width: ListView.view.width
            height: b.height
            Bubble {
                id: b
                message: parent.modelData
                maxWidth: parent.width * 0.78
                x: outgoing ? parent.width - width - Theme.pageMargin : Theme.pageMargin
            }
        }
    }

    TextBox {
        id: compose
        anchors { left: parent.left; right: parent.right; bottom: emoji.visible ? emoji.top : bar.top; margins: Theme.pageMargin }
        placeholder: "digite uma mensagem"
        onAccepted: page.send()
    }

    function toggleEmoji() { emoji.visible = !emoji.visible }

    // "emoji" on the app bar opens the emoji over it; a tap adds one.
    EmojiPanel {
        id: emoji
        anchors { left: parent.left; right: parent.right; bottom: bar.top }
        visible: false
        onPicked: (e) => { compose.text += e }
    }

    AppBar {
        id: bar
        buttons: [
            AppBarButton { icon: "send"; text: "enviar"; enabled: compose.text.trim().length > 0; onClicked: page.send() },
            AppBarButton { icon: "emoji"; text: "emoji"; onClicked: page.toggleEmoji() }
        ]
    }

    MessageBox {
        id: failure
        title: "Não foi possível enviar"
        buttons: ["ok"]
    }
    Connections {
        target: page.messaging
        function onFailed(message) { failure.message = message; failure.show() }
    }
}
