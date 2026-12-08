# mosaic-messaging

The SMS app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile: the "conversas" list and the conversation view with accent-coloured speech bubbles.

| Conversations | Conversation | New message |
|---|---|---|
| ![Conversations](docs/screenshots/threads.png) | ![Conversation](docs/screenshots/conversation.png) | ![New](docs/screenshots/new.png) |

(Screenshots use demo data, `MOSAIC_MESSAGING_DEMO=1`.)

## What works

- Conversation list, newest first: name or number, a two-line preview (in the accent colour while unread), time / weekday / date on the right. Press and hold to delete a conversation.
- Conversation: received messages on the left in the accent colour with the tail at the top, sent ones on the right in a lighter shade with the tail at the bottom; time in each bubble, "enviando…" and "falha ao enviar" while sending or when it failed.
- New message with a "Para" field; the AppBar's "enviar" sends. No attachments: ModemManager sends no MMS.

## How it talks to the modem

Through ModemManager on the system bus:

- On start and every few seconds it lists `org.freedesktop.ModemManager1.Modem.Messaging` and imports SMS it hasn't seen (received and complete, or sent).
- Sending creates an SMS object with `Messaging.Create({number, text})` and calls `Sms.Send()` on it.
- History lives in `~/.local/share/mosaic/messages.json` (the modem only has room for a few messages); messages are never deleted from the modem.

Conversations show the contact's name from People (`~/.local/share/mosaic/contacts.json`, matched on the last 8 to 11 digits) and fall back to the number. `mosaic-messaging --to <number>` opens that conversation directly (People's "enviar SMS").

Part of Mosaic — see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls), [mosaic-settings](https://github.com/mateusseiboth/mosaic-settings) and [mosaic-greeter](https://github.com/mateusseiboth/mosaic-greeter).

- Emoji: the app bar's "emoji" button opens a panel over it with five kinds (carinhas, gestos, corações, coisas, natureza); a tap adds the emoji to the message. Tests: `tests/run.sh` (qmltestrunner).

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-messaging
cd mosaic-messaging
cargo run                           # real modem
MOSAIC_MESSAGING_DEMO=1 cargo run   # made-up conversations, nothing is sent or saved
```

Install `target/release/mosaic-messaging` in `PATH` and `dist/org.mosaic.Messaging.desktop` in `/usr/share/applications`.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
