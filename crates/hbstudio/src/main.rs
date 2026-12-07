//! The `hbstudio` executable (contract 49; S2-CG plan 7.4; `hbstudio.md` 49.3 item 5): a few
//! lines that start the assembly of the library on the platform of the running machine. It has
//! no console window and reads no command line and no environment variable (ST-4).
//!
//! The app folders of the running user and the product pack place beside this executable come
//! from `hbs_workspace::app_places`, which needs the path of this executable (plan OD-43;
//! `hbstudio.md` 49.20 item 2). The user pack place is not read in stage 2
//! (`hbs_workspace.md` 27.30 item 2). A path that cannot be found, a start that fails and a
//! main window that does not open are the only failures no window can show: their text goes to
//! the standard error stream (a sink when no console is attached) and the exit code is not
//! zero (49.3 item 4).
#![windows_subsystem = "windows"]

use std::cell::{Cell, RefCell};
use std::process::ExitCode;
use std::rc::Rc;

use gpui::Entity;
use hbs_workspace::PackPlaceInputs;
use hbstudio::{AppInputs, Assembly, AssemblyEvent};

/// The head of the text of an executable whose own path cannot be found (49.3 item 5). It is
/// written before the settings are read, so in the default language, English (ADR 0037 A.2).
const EXECUTABLE_UNKNOWN: &str = "The executable's path is unknown";

fn main() -> ExitCode {
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{EXECUTABLE_UNKNOWN}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let places = hbs_workspace::app_places(&executable);
    // The app folder's pack templates beside the executable: the bench setup wizard lists them
    // (package UXR-W3H).
    let mut packs = PackPlaceInputs::new(places.product_packs)
        .with_trust_root(places.machine_root)
        .with_templates(places.templates);
    if let Ok(user) = places.user_packs {
        packs = packs.with_user(user);
    }
    let Some(engine) = hbstudio::EnginePlace::new(places.engine) else {
        eprintln!("{EXECUTABLE_UNKNOWN}");
        return ExitCode::FAILURE;
    };
    let inputs = AppInputs::new(places.folders)
        .with_pack_places(packs)
        .with_engine(engine);
    let failed = Rc::new(Cell::new(false));
    // The assembly lives until the application ends (49.15, the executable's duty).
    let held: Rc<RefCell<Option<Entity<Assembly>>>> = Rc::default();
    let application = gpui_platform::application();
    {
        let failed = Rc::clone(&failed);
        let held = Rc::clone(&held);
        application.run(move |cx| match Assembly::start(inputs, cx) {
            Ok(assembly) => {
                cx.subscribe(&assembly, move |_, event, _| {
                    if let AssemblyEvent::WindowFailed(error) | AssemblyEvent::KeysLost(error) =
                        event
                    {
                        eprintln!("{}", error.message_in(hbs_ui::UiLanguage::English));
                        failed.set(true);
                    }
                })
                .detach();
                *held.borrow_mut() = Some(assembly);
            }
            Err(error) => {
                eprintln!("{}", error.message_in(hbs_ui::UiLanguage::English));
                failed.set(true);
                cx.quit();
            }
        });
    }
    drop(held);
    if failed.get() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
