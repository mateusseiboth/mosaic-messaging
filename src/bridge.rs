//! `Messaging` QML element: threads and the open conversation as JSON,
//! send / delete actions. Modem work runs on a worker thread.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, threads_json)]
        /// The number whose conversation is open ("" = none).
        #[qproperty(QString, current)]
        #[qproperty(QString, conversation_json)]
        type Messaging = super::MessagingRust;

        #[qinvokable]
        fn open(self: Pin<&mut Messaging>, number: &QString);
        #[qinvokable]
        fn send(self: Pin<&mut Messaging>, number: &QString, text: &QString);
        #[qinvokable]
        fn delete_thread(self: Pin<&mut Messaging>, number: &QString);
        /// The contact's name for `number` (People), or the number itself.
        #[qinvokable]
        fn display_name(self: &Messaging, number: &QString) -> QString;

        #[qsignal]
        fn failed(self: Pin<&mut Messaging>, message: &QString);
    }

    impl cxx_qt::Threading for Messaging {}
    impl cxx_qt::Initialize for Messaging {}
}

use core::pin::Pin;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::contacts;
use crate::store::{self, Message, Store};

enum Job {
    Send { number: String, text: String, index: usize },
}

#[derive(Default)]
pub struct MessagingRust {
    threads_json: QString,
    current: QString,
    conversation_json: QString,
    store: Store,
    jobs: Option<Sender<Job>>,
}

impl cxx_qt::Initialize for qobject::Messaging {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().store = Store::open();
        self.as_mut().publish();

        let (tx, rx) = mpsc::channel::<Job>();
        self.as_mut().rust_mut().jobs = Some(tx);
        let qt = self.qt_thread();
        let demo = std::env::var("MOSAIC_MESSAGING_DEMO").as_deref() == Ok("1");

        std::thread::spawn(move || {
            let conn = if demo { None } else { zbus::block_on(zbus::Connection::system()).ok() };
            loop {
                // New SMS from the modem: import on the Qt thread's store copy.
                if let Some(c) = conn.as_ref() {
                    let mut scratch = Store::default();
                    let known = qt_known_paths(&qt);
                    scratch.messages = known;
                    if zbus::block_on(store::import(c, &mut scratch)) {
                        let fresh: Vec<Message> = scratch.messages.into_iter().filter(|m| !m.mm_path.is_empty()).collect();
                        let _ = qt.queue(move |o| o.merge(fresh));
                    }
                }
                match rx.recv_timeout(Duration::from_secs(4)) {
                    Ok(Job::Send { number, text, index }) => {
                        let result = match conn.as_ref() {
                            Some(c) => zbus::block_on(store::send(c, &number, &text)).map_err(|e| e.to_string()),
                            None if demo => Ok(String::new()),
                            None => Err("sem conexão com o sistema".to_string()),
                        };
                        let _ = qt.queue(move |o| o.sent(index, result));
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
    }
}

/// Paths already in the store, so `import` only fetches new SMS. The worker
/// can't touch the QObject, so it asks for a copy and waits briefly.
fn qt_known_paths(qt: &cxx_qt::CxxQtThread<qobject::Messaging>) -> Vec<Message> {
    let (tx, rx) = mpsc::channel();
    let _ = qt.queue(move |o| {
        let known: Vec<Message> = o.store.messages.iter().filter(|m| !m.mm_path.is_empty()).cloned().collect();
        let _ = tx.send(known);
    });
    rx.recv_timeout(Duration::from_secs(2)).unwrap_or_default()
}

impl qobject::Messaging {
    fn publish(mut self: Pin<&mut Self>) {
        let names = contacts::load();
        let mut threads = self.store.threads();
        for t in threads.iter_mut() {
            t.name = contacts::find_name(&names, &t.number).unwrap_or_default();
        }
        let threads = serde_json::to_string(&threads).unwrap_or_else(|_| "[]".into());
        let conv = serde_json::to_string(&self.store.conversation(&self.current.to_string())).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_threads_json(QString::from(&threads));
        self.as_mut().set_conversation_json(QString::from(&conv));
    }

    fn merge(mut self: Pin<&mut Self>, fresh: Vec<Message>) {
        let current = self.current.to_string();
        {
            let mut r = self.as_mut().rust_mut();
            for mut m in fresh {
                if r.store.messages.iter().any(|x| x.mm_path == m.mm_path) {
                    continue;
                }
                // Reading the conversation right now: it's read.
                if m.number == current {
                    m.read = true;
                }
                r.store.messages.push(m);
            }
            r.store.save();
        }
        self.publish();
    }

    fn open(mut self: Pin<&mut Self>, number: &QString) {
        self.as_mut().set_current(number.clone());
        let n = number.to_string();
        if self.as_mut().rust_mut().store.mark_read(&n) {
            self.store.save();
        }
        self.publish();
    }

    fn send(mut self: Pin<&mut Self>, number: &QString, text: &QString) {
        let (number, text) = (number.to_string().trim().to_string(), text.to_string());
        if number.is_empty() || text.trim().is_empty() {
            return;
        }
        let index = {
            let mut r = self.as_mut().rust_mut();
            r.store.messages.push(Message {
                number: number.clone(),
                text: text.clone(),
                time: store::now(),
                outgoing: true,
                status: "sending".into(),
                read: true,
                mm_path: String::new(),
            });
            r.store.save();
            r.store.messages.len() - 1
        };
        self.as_mut().publish();
        if let Some(tx) = &self.jobs {
            let _ = tx.send(Job::Send { number, text, index });
        }
    }

    fn sent(mut self: Pin<&mut Self>, index: usize, result: Result<String, String>) {
        let err = {
            let mut r = self.as_mut().rust_mut();
            let err = match (&result, r.store.messages.get_mut(index)) {
                (Ok(path), Some(m)) => {
                    m.status = "sent".into();
                    m.mm_path = path.clone();
                    None
                }
                (Err(e), Some(m)) => {
                    m.status = "failed".into();
                    Some(e.clone())
                }
                _ => None,
            };
            r.store.save();
            err
        };
        self.as_mut().publish();
        if let Some(e) = err {
            self.as_mut().failed(&QString::from(&e));
        }
    }

    fn display_name(&self, number: &QString) -> QString {
        let number = number.to_string();
        QString::from(&contacts::find_name(&contacts::load(), &number).unwrap_or(number))
    }

    fn delete_thread(mut self: Pin<&mut Self>, number: &QString) {
        let n = number.to_string();
        {
            let mut r = self.as_mut().rust_mut();
            r.store.delete_thread(&n);
            r.store.save();
        }
        self.publish();
    }
}
