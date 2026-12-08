use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let files = ["qml/Main.qml", "qml/ThreadsPage.qml", "qml/ConversationPage.qml", "qml/Bubble.qml", "qml/EmojiPanel.qml"].map(QmlFile::from);
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.Messaging").qml_files(files))
        .qt_module("Quick")
        .include_dir("include")
        .file("src/bridge.rs")
        .build();
}
