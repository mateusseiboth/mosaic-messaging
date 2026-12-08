import QtQuick
import QtTest
import Mosaic.Controls
import "../qml"

// The emoji panel: pages of emoji by kind, a tap hands one to the message.
TestCase {
    name: "EmojiPanel"
    width: 432; height: 400
    visible: true
    when: windowShown

    EmojiPanel { id: panel; width: 432 }
    SignalSpy { id: picked; target: panel; signalName: "picked" }

    function test_each_kind_has_emoji() {
        verify(panel.kinds.length >= 4)
        for (const kind of panel.kinds) verify(kind.emoji.length >= 12, kind.name)
    }

    function test_tapping_hands_the_emoji_over() {
        panel.kind = 0
        wait(50)
        const first = findChild(panel, "emoji-0")
        verify(first)
        mouseClick(first)
        compare(picked.count, 1)
        compare(picked.signalArguments[0][0], panel.kinds[0].emoji[0])
    }
}
