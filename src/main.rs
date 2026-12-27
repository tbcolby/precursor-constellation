//! Constellation on Xous. No network, discovery, motors, or capture path.
mod app;
mod archive;
use archive::{Job, Reply};
use constellation_core::{App, Effect, View, ENTER, F1};
use num_traits::{FromPrimitive, ToPrimitive};
use precursor_appkit::{app as kit, rng, store};
const SERVER_NAME: &str = "_Constellation_";
#[derive(Debug, num_derive::FromPrimitive, num_derive::ToPrimitive)]
enum AppOp {
    Redraw,
    Rawkeys,
    FocusChange,
    BasisChanged,
    Complete,
    Quit,
}
fn fresh(trng: Option<&rng::Trng>) -> Option<String> {
    let t = trng?;
    Some(format!(
        "{:08x}{:08x}{:08x}",
        t.try_u32().ok()?,
        t.try_u32().ok()?,
        t.try_u32().ok()?
    ))
}
fn main() -> ! {
    log_server::init_wait().unwrap();
    log::set_max_level(log::LevelFilter::Info);
    let xns = xous_names::XousNames::new().unwrap();
    let sid = xns
        .register_name(SERVER_NAME, None)
        .expect("constellation name");
    let reg = kit::register(
        &xns,
        sid,
        gam::APP_NAME_CONSTELLATION,
        gam::UxType::Framebuffer,
        kit::Opcodes {
            redraw: AppOp::Redraw.to_u32().unwrap(),
            rawkeys: AppOp::Rawkeys.to_u32(),
            focus_change: AppOp::FocusChange.to_u32(),
            got_input: None,
        },
    );
    let mut screen = reg.screen.buffered();
    let (write, done) = archive::worker(
        xous::connect(sid).unwrap(),
        AppOp::Complete.to_usize().unwrap(),
    );
    store::watch_bases(
        xous::connect(sid).unwrap(),
        AppOp::BasisChanged.to_usize().unwrap(),
    );
    let trng = rng::Trng::new(&xns).ok();
    let mut a = App::default();
    a.blocked = true;
    let mut disk = constellation_core::surface::Disk::default();
    let mut fg = false;
    let mut generation = 0u32;
    let mut loading = false;
    loop {
        let msg = xous::receive_message(sid).unwrap();
        let mut reload = false;
        match FromPrimitive::from_usize(msg.body.id()) {
            Some(AppOp::Redraw) => screen.invalidate(),
            Some(AppOp::FocusChange) => xous::msg_scalar_unpack!(msg, code, _, _, _, {
                screen.invalidate();
                fg = kit::focus_state(code) == gam::FocusState::Foreground;
                if fg {
                    screen.refresh_size();
                    reload = !a.busy && !loading;
                }
            }),
            Some(AppOp::BasisChanged) => {
                generation = generation.wrapping_add(1);
                a = App::default();
                a.blocked = true;
                loading = false;
                reload = fg;
                screen.invalidate()
            }
            Some(AppOp::Rawkeys) if fg => xous::msg_scalar_unpack!(msg, k1, k2, k3, k4, {
                for c in [k1, k2, k3, k4]
                    .into_iter()
                    .filter_map(|k| char::from_u32(k as u32))
                    .filter(|c| *c != '\0')
                {
                    let id = if matches!(c, F1 | ENTER) && a.view == View::Keep {
                        fresh(trng.as_ref())
                    } else {
                        None
                    };
                    match a.key(c, id.as_deref().unwrap_or(""), None) {
                        Some(Effect::Leave) => {
                            kit::leave(&screen);
                            fg = false;
                            break;
                        }
                        Some(e) => {
                            if write.send((generation, Job::Save(e))).is_err() {
                                a.fail("Storage unavailable")
                            }
                            break;
                        }
                        None => {
                            if a.blocked && !loading && a.view == View::Book {
                                reload = true;
                            }
                        }
                    }
                }
            }),
            Some(AppOp::Complete) => {
                while let Ok((epoch, r)) = done.try_recv() {
                    if epoch != generation {
                        continue;
                    }
                    match r {
                        Reply::Read(contents) => {
                            let (rows, n) = *contents;
                            loading = false;
                            a.load(rows, n);
                            a.status.clear()
                        }
                        Reply::Wrote(e) => a.done(e),
                        Reply::Error(reason) => {
                            a.blocked = true;
                            loading = false;
                            a.fail(reason)
                        }
                    }
                }
            }
            Some(AppOp::Quit) => break,
            _ => continue,
        }
        if reload {
            loading = write.send((generation, Job::Load)).is_ok();
            a.blocked = true;
            a.status = "Opening local book".into();
        }
        if fg {
            app::paint(&screen, &a.scene(), &mut disk)
        }
    }
    drop(write);
    kit::shutdown(&xns, sid)
}
