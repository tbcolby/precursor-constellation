//! Single PDDB worker. Each plate is its own key. Rebuild the book from keys on open.
use constellation_core::{
    night::Night,
    records::{Plate, MAX_BOOK},
    Effect,
};
use precursor_appkit::store::Store;
use std::sync::mpsc::{channel, Receiver, Sender};
pub type Rows = (Vec<Plate>, Option<Night>);
pub enum Job {
    Load,
    Save(Effect),
}
pub enum Reply {
    Read(Box<Rows>),
    Wrote(Effect),
    Error(&'static str),
}
const LOCKED: &str = "Locked / full. Retry";
const BAD: &str = "Unknown book. Read only";
fn read(st: &Store) -> Result<Rows, &'static str> {
    let mut keys = st.keys().map_err(|_| LOCKED)?;
    keys.sort();
    if keys.len() > MAX_BOOK + 1 {
        return Err("Book full. Read only");
    }
    let mut rows = vec![];
    let mut trace = None;
    for k in keys {
        let raw = st.read_bytes(&k).map_err(|_| LOCKED)?.ok_or(BAD)?;
        if k == "night" {
            trace = Some(Night::checked(&raw).ok_or(BAD)?)
        } else {
            let p = Plate::checked(&raw).ok_or(BAD)?;
            if k.len() != 28
                || !k.starts_with('p')
                || !k.as_bytes()[1].is_ascii_digit()
                || !k.as_bytes()[2].is_ascii_digit()
                || k.as_bytes()[3] != b'-'
                || !k.ends_with(&p.id)
                || rows.iter().any(|x: &Plate| x.id == p.id)
            {
                return Err(BAD);
            }
            rows.push(p);
        }
    }
    Ok((rows, trace))
}
fn run(st: &Store, job: Job, basis: &Option<String>) -> Result<Reply, &'static str> {
    if basis.is_none() || &st.target_basis() != basis {
        return Err("Basis changed. Reopen");
    }
    let (rows, night) = read(st)?;
    let Job::Save(effect) = job else {
        return Ok(Reply::Read(Box::new((rows, night))));
    };
    let (key, bytes) = match &effect {
        Effect::Write(p) => {
            if rows.len() >= MAX_BOOK || rows.iter().any(|r| r.id == p.id) {
                return Err("Book full or ID in use");
            }
            let k = format!("p{:02}-{}", rows.len(), p.id);
            (k, serde_json::to_vec(p).map_err(|_| BAD)?)
        }
        Effect::Trace(t) => ("night".into(), serde_json::to_vec(t).map_err(|_| BAD)?),
        Effect::Leave => return Err(BAD),
    };
    if st.target_basis() != *basis {
        return Err(LOCKED);
    }
    if let Some(b) = st.basis_of(&key).map_err(|_| LOCKED)? {
        if key != "night" || Some(&b) != basis.as_ref() {
            return Err("Wrong basis. Reopen");
        }
    }
    st.write_bytes(&key, &bytes).map_err(|_| LOCKED)?;
    if st.target_basis() != *basis
        || st.read_bytes(&key).map_err(|_| LOCKED)?.as_deref() != Some(&bytes)
    {
        return Err("Unverified. Check book");
    }
    Ok(Reply::Wrote(effect))
}
pub type Work = (u32, Job);
pub fn worker(callback: xous::CID, op: usize) -> (Sender<Work>, Receiver<(u32, Reply)>) {
    let (tx, rx) = channel::<Work>();
    let (reply, answer) = channel();
    std::thread::spawn(move || {
        let st = Store::open("constellation.frames.v1");
        let mut basis = None;
        while let Ok((generation, job)) = rx.recv() {
            if matches!(job, Job::Load) {
                basis = st.target_basis();
            }
            let result = run(&st, job, &basis).unwrap_or_else(Reply::Error);
            if reply.send((generation, result)).is_err() {
                break;
            }
            if xous::send_message(callback, xous::Message::new_scalar(op, 0, 0, 0, 0)).is_err() {
                break;
            }
        }
    });
    (tx, answer)
}
