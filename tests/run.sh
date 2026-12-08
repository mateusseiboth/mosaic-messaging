#!/bin/sh
# QML tests, without a display (QtTest module and mosaic-controls next door).
cd "$(dirname "$0")/.." || exit 1
QT_QPA_PLATFORM=${QT_QPA_PLATFORM:-offscreen} QML_XHR_ALLOW_FILE_READ=1 \
    exec qmltestrunner -import ../mosaic-controls/qml -input tests "$@"
