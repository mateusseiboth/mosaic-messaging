//! Message history: kept in a JSON file of our own (the modem only has room
//! for a few messages), filled from ModemManager and by what we send.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use zbus::proxy::{Builder, CacheProperties};
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Proxy, Variant};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub number: String,
    pub text: String,
    /// Unix seconds.
    pub time: i64,
    pub outgoing: bool,
    /// "sent", "sending", "failed", "received"
    pub status: String,
    pub read: bool,
    /// ModemManager SMS object path, to avoid importing the same SMS twice.
    #[serde(default)]
    pub mm_path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Thread {
    pub number: String,
    pub last_text: String,
    pub time: i64,
    pub unread: usize,
    pub last_outgoing: bool,
    /// The contact's name from People, "" when the number isn't saved.
    pub name: String,
}

#[derive(Default)]
pub struct Store {
    pub messages: Vec<Message>,
    path: PathBuf,
    demo: bool,
}

impl Store {
    pub fn open() -> Self {
        let demo = std::env::var("MOSAIC_MESSAGING_DEMO").as_deref() == Ok("1");
        let dir = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share"))
            .join("mosaic");
        let path = dir.join("messages.json");
        let messages = if demo {
            demo_messages()
        } else {
            fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
        };
        Self { messages, path, demo }
    }

    pub fn save(&self) {
        if self.demo {
            return;
        }
        if let Some(dir) = self.path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.messages) {
            // Write then rename, so a crash never leaves half a file.
            let tmp = self.path.with_extension("json.tmp");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &self.path);
            }
        }
    }

    /// Conversations, most recent first.
    pub fn threads(&self) -> Vec<Thread> {
        let mut by: HashMap<&str, Thread> = HashMap::new();
        for m in &self.messages {
            let t = by.entry(&m.number).or_insert_with(|| Thread {
                number: m.number.clone(),
                last_text: String::new(),
                time: i64::MIN,
                unread: 0,
                last_outgoing: false,
                name: String::new(),
            });
            if !m.read && !m.outgoing {
                t.unread += 1;
            }
            if m.time >= t.time {
                t.time = m.time;
                t.last_text = m.text.clone();
                t.last_outgoing = m.outgoing;
            }
        }
        let mut list: Vec<Thread> = by.into_values().collect();
        list.sort_by(|a, b| b.time.cmp(&a.time));
        list
    }

    pub fn conversation(&self, number: &str) -> Vec<Message> {
        let mut v: Vec<Message> = self.messages.iter().filter(|m| m.number == number).cloned().collect();
        v.sort_by_key(|m| m.time);
        v
    }

    pub fn mark_read(&mut self, number: &str) -> bool {
        let mut changed = false;
        for m in self.messages.iter_mut().filter(|m| m.number == number && !m.read) {
            m.read = true;
            changed = true;
        }
        changed
    }

    pub fn delete_thread(&mut self, number: &str) {
        self.messages.retain(|m| m.number != number);
    }
}

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// ModemManager

const MM: &str = "org.freedesktop.ModemManager1";

async fn proxy<'a>(c: &Connection, path: &'a str, iface: &'a str) -> zbus::Result<Proxy<'a>> {
    Builder::<Proxy>::new(c)
        .destination(MM)
        .path(path)
        .interface(iface)
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

async fn modem(c: &Connection) -> Option<OwnedObjectPath> {
    let om = proxy(c, "/org/freedesktop/ModemManager1", "org.freedesktop.DBus.ObjectManager").await.ok()?;
    let objs: HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>> =
        om.call("GetManagedObjects", &()).await.ok()?;
    objs.into_keys().next()
}

/// Bring in SMS the modem has that we don't. Returns true if anything was added.
pub async fn import(c: &Connection, store: &mut Store) -> bool {
    let Some(m) = modem(c).await else { return false };
    let Ok(msg) = proxy(c, m.as_str(), "org.freedesktop.ModemManager1.Modem.Messaging").await else { return false };
    let paths: Vec<OwnedObjectPath> = msg.call("List", &()).await.unwrap_or_default();
    let mut added = false;
    for p in paths {
        if store.messages.iter().any(|x| x.mm_path == p.as_str()) {
            continue;
        }
        let Ok(sms) = proxy(c, p.as_str(), "org.freedesktop.ModemManager1.Sms").await else { continue };
        // MMSmsPduType: 1 deliver (received), 2 submit (sent)
        let pdu: u32 = sms.get_property("PduType").await.unwrap_or(0);
        // MMSmsState: 3 received, 5 sent
        let state: u32 = sms.get_property("State").await.unwrap_or(0);
        if pdu == 1 && state != 3 {
            continue; // still arriving (multipart)
        }
        let number: String = sms.get_property("Number").await.unwrap_or_default();
        let text: String = sms.get_property("Text").await.unwrap_or_default();
        let stamp: String = sms.get_property("Timestamp").await.unwrap_or_default();
        store.messages.push(Message {
            number,
            text,
            time: parse_timestamp(&stamp).unwrap_or_else(now),
            outgoing: pdu == 2,
            status: if pdu == 2 { "sent".into() } else { "received".into() },
            read: pdu == 2,
            mm_path: p.to_string(),
        });
        added = true;
    }
    added
}

/// Send through the modem: create the SMS object, then Send() it.
pub async fn send(c: &Connection, number: &str, text: &str) -> zbus::Result<String> {
    let m = modem(c).await.ok_or_else(|| zbus::Error::Failure("nenhum modem encontrado".into()))?;
    let msg = proxy(c, m.as_str(), "org.freedesktop.ModemManager1.Modem.Messaging").await?;
    let mut props: HashMap<&str, Variant> = HashMap::new();
    props.insert("number", Variant::from(number));
    props.insert("text", Variant::from(text));
    let path: OwnedObjectPath = msg.call("Create", &(props,)).await?;
    proxy(c, path.as_str(), "org.freedesktop.ModemManager1.Sms").await?.call::<_, _, ()>("Send", &()).await?;
    Ok(path.to_string())
}

/// ModemManager timestamps look like "2026-12-06T16:45:02-04:00" (or with "+04" style offsets).
fn parse_timestamp(s: &str) -> Option<i64> {
    let (date, rest) = s.split_once('T')?;
    let mut d = date.split('-').map(|x| x.parse::<i64>());
    let (y, mo, da) = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?);
    let time_end = rest.find(['+', '-', 'Z']).unwrap_or(rest.len());
    let mut t = rest[..time_end].split(':').map(|x| x.split('.').next().unwrap_or("0").parse::<i64>());
    let (h, mi, se) = (t.next()?.ok()?, t.next()?.ok()?, t.next().and_then(|r| r.ok()).unwrap_or(0));
    let offset = {
        let o = &rest[time_end..];
        if o.is_empty() || o == "Z" {
            0
        } else {
            let sign = if o.starts_with('-') { -1 } else { 1 };
            let digits: String = o[1..].chars().filter(|c| c.is_ascii_digit()).collect();
            let (oh, om) = match digits.len() {
                0 => (0, 0),
                1 | 2 => (digits.parse().unwrap_or(0), 0),
                _ => (digits[..2].parse().unwrap_or(0), digits[2..].parse().unwrap_or(0)),
            };
            sign * (oh * 3600 + om * 60)
        }
    };
    // Days since 1970-01-01 (civil from days, Howard Hinnant's algorithm).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (mo + if mo > 2 { -3 } else { 9 }) + 2) / 5 + da - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + h * 3600 + mi * 60 + se - offset)
}

// ---------------------------------------------------------------------------
// Demo data for screenshots (MOSAIC_MESSAGING_DEMO=1).

fn demo_messages() -> Vec<Message> {
    let t = now();
    let m = |number: &str, text: &str, ago: i64, outgoing: bool, read: bool| Message {
        number: number.into(),
        text: text.into(),
        time: t - ago,
        outgoing,
        status: if outgoing { "sent".into() } else { "received".into() },
        read,
        mm_path: String::new(),
    };
    vec![
        m("Ana", "Oi! Tudo certo para hoje?", 3600 * 2, false, true),
        m("Ana", "Tudo! Que horas você chega?", 3600 * 2 - 120, true, true),
        m("Ana", "Lá pelas 19h. Te encontro na entrada", 3600, false, true),
        m("Ana", "Combinado 👍", 3500, true, true),
        m("Ana", "Chego em 10 minutos, me espera na entrada", 600, false, false),
        m("Pedro", "Bora jogar hoje?", 3600 * 5, false, false),
        m("+55 67 99123-4567", "Seu código de verificação é 482913", 86400, false, true),
        m("Mãe", "Não esquece de ligar pra sua avó", 86400 * 2, false, true),
        m("Mãe", "Pode deixar, ligo amanhã", 86400 * 2 - 300, true, true),
        m("Operadora", "Seu pacote de dados foi renovado.", 86400 * 4, false, true),
    ]
}

#[cfg(test)]
mod tests {
    use super::parse_timestamp;

    #[test]
    fn timestamps() {
        assert_eq!(parse_timestamp("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_timestamp("2026-12-06T16:45:02-04:00"), Some(1796589902));
        assert_eq!(parse_timestamp("2026-12-06T20:45:02+00"), Some(1796589902));
    }
}
