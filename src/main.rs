mod job;
mod navigation;
mod records;
use drivewren::*;
use gtk::{
    glib, prelude::*, Application, ApplicationWindow, Button, ComboBoxText, Label, Orientation::*,
};
use records::*;
use serde_json::{json, Value as V};
use std::{
    cell::RefCell,
    fs,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    time::Duration,
};
fn label(t: &str) -> Label {
    let l = Label::new(Some(t));
    l.set_xalign(0.);
    l.set_wrap(true);
    l
}
fn main() -> glib::ExitCode {
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("Start DriveWren as a normal user");
        return glib::ExitCode::FAILURE;
    }
    unsafe {
        libc::umask(0o077);
    }
    let app = Application::builder()
        .application_id("com.wrenluma.drivewren")
        .build();
    configure(&app);
    app.run()
}
fn configure(app: &Application) {
    let current = Rc::new(RefCell::new(None::<Button>));
    app.connect_activate(move |app|{
if let Some(w)=app.active_window(){if let Some(home)=current.borrow().as_ref(){if home.is_sensitive(){home.emit_clicked();}}w.present();return}
let dir=Rc::new(glib::user_data_dir().join("drivewren"));if let Err(e)=fs::create_dir_all(&*dir){eprintln!("{e}");return}
let win=ApplicationWindow::builder().application(app).title("DriveWren").default_width(820).default_height(690).build();
let page=gtk::Box::new(Vertical,12);page.set_margin_top(22);page.set_margin_bottom(22);page.set_margin_start(26);page.set_margin_end(26);
let library=gtk::Box::new(Vertical,10);

let title=label("Drive Refresh");title.add_css_class("title-1");page.append(&title);let intro=label("");page.append(&intro);
let row=gtk::Box::new(Horizontal,8);let drives=ComboBoxText::new();drives.set_hexpand(true);row.append(&drives);
let reload=Button::with_label("Rescan");row.append(&reload);page.append(&row);
let details=label("Select a drive to see its details.");page.append(&details);
let diagnostics=Rc::new(std::cell::Cell::new(false));
let hardware=label("");hardware.set_selectable(true);page.append(&hardware);
let bar=gtk::ProgressBar::new();page.append(&bar);
let status=label("");page.append(&status);
let buttons=gtk::Box::new(Horizontal,8);let start=Button::with_label("Start");start.add_css_class("suggested-action");start.set_hexpand(true);start.set_sensitive(false);buttons.append(&start);
let stop=Button::with_label("Stop safely");stop.set_sensitive(false);buttons.append(&stop);page.append(&buttons);
let advanced=gtk::Expander::new(Some("Drive notes & schedule"));let options=gtk::Box::new(Vertical,8);
let notes=gtk::Entry::builder().placeholder_text("Custom drive name and storage location").max_length(90).build();options.append(&notes);
options.append(&label("Maintenance interval in calendar months"));let months=gtk::SpinButton::with_range(1.,60.,1.);months.set_value(6.);options.append(&months);
let apply=Button::with_label("Save drive settings");options.append(&apply);
let risks=gtk::Box::new(Vertical,8);page.append(&risks);for t in ["Forced rewrite • Disabled – interruption may destroy data","Destructive test • Disabled – erases all data"]{let b=Button::with_label(t);b.set_sensitive(false);risks.append(&b)}
advanced.set_child(Some(&options));page.append(&advanced);
let home=navigation::build(&win,&page,&library,&dir,{
let diagnostics=diagnostics.clone();let reload=reload.clone();let hardware=hardware.clone();let advanced=advanced.clone();let start=start.clone();let status=status.clone();let bar=bar.clone();
move |is_advanced|{
diagnostics.set(is_advanced);advanced.set_visible(!is_advanced);advanced.set_expanded(false);risks.set_visible(is_advanced);hardware.set_visible(is_advanced);hardware.set_text("");
title.set_text(if is_advanced{"Advanced Maintenance"}else{"Drive Refresh"});
intro.set_text(if is_advanced{"Read a SMART health snapshot without scanning the disk. Select a drive to inspect its hardware details."}else{"Read every logical block and check SMART health before and after the scan. DriveWren does not rewrite data. Any internal SSD refresh depends on firmware and cannot be guaranteed."});
start.set_label(if is_advanced{"Run SMART check"}else{"Start read-only scan"});start.set_sensitive(false);status.set_text("");bar.set_fraction(0.);reload.emit_clicked();
}});
current.replace(Some(home.clone()));
library.append(&gtk::Separator::new(Horizontal));let heading=label("Maintenance history  ·  All drives");heading.add_css_class("heading");library.append(&heading);
let past=ComboBoxText::new();library.append(&past);let actions=gtk::Box::new(Horizontal,8);
let preview=Button::with_label("Preview / Print PDF");let export=Button::with_label("Export history");let folder=Button::with_label("Reports & logs");
for b in [&preview,&export,&folder]{actions.append(b)}library.append(&actions);
let list=Rc::new(RefCell::new(Vec::<V>::new()));
let refresh=Rc::new({let dir=dir.clone();let past=past.clone();let drives=drives.clone();move||{
past.remove_all();for r in history(&dir){let id=r["stamp"].to_string();
if !dir.join(format!("{id}.pdf")).exists(){let _=report(&dir,&r);}
past.append(Some(&id),&format!("{}   {}   {}   {}",field(&r,"start"),field(&r["disk"],"model"),field(&r,"mode"),field(&r,"result")))}
past.set_active(Some(0));drives.emit_by_name::<()>("changed",&[]);}});
preview.connect_clicked({let past=past.clone();let dir=dir.clone();let status=status.clone();move |_|if let Some(id)=past.active_id(){if std::process::Command::new("xdg-open").arg(dir.join(format!("{id}.pdf"))).spawn().is_err(){status.set_text("Install xdg-utils and a PDF viewer")}}});
folder.connect_clicked({let dir=dir.clone();move |_|{let _=std::process::Command::new("xdg-open").arg(&*dir).spawn();}});
export.connect_clicked({let dir=dir.clone();let status=status.clone();move |_|{let path=dir.join("history.json");match save(&path,&json!(history(&dir))){Ok(())=>status.set_text(&format!("Saved {}",path.display())),Err(e)=>status.set_text(&e.to_string())}}});
let selected=Rc::new({let list=list.clone();let drives=drives.clone();move||drives.active().and_then(|i|list.borrow().get(i as usize).cloned())});
let settings=dir.join("settings.json");
let prefs=Rc::new(RefCell::new(serde_json::from_slice::<V>(&fs::read(&settings).unwrap_or_default()).unwrap_or(json!({}))));
apply.connect_clicked({let selected=selected.clone();let prefs=prefs.clone();let notes=notes.clone();let months=months.clone();let refresh=refresh.clone();let status=status.clone();move |_|if let Some(d)=selected(){prefs.borrow_mut()[field(&d,"id")]=json!({"notes":notes.text().as_str(),"months":months.value_as_int()});if let Err(e)=save(&settings,&prefs.borrow()){status.set_text(&e.to_string())}refresh()}});
drives.connect_changed({let selected=selected.clone();let dir=dir.clone();let notes=notes.clone();let months=months.clone();let start=start.clone();let status=status.clone();let bar=bar.clone();move |_|{
start.set_sensitive(false);apply.set_sensitive(false);bar.set_fraction(0.);
hardware.set_text("");let Some(d)=selected()else{notes.set_text("");months.set_value(6.);details.set_text("Select a drive to see its details.");return};
let id=field(&d,"id");hardware.set_text(&format!("Hardware ID   {id}\nCapacity   {} bytes     •     Device   {}",d["size"],field(&d,"maj:min")));let p=&prefs.borrow()[id];let m=p["months"].as_u64().unwrap_or(6);months.set_value(m as f64);notes.set_text(p["notes"].as_str().unwrap_or(""));
let rows=history(&dir);let last=rows.iter().find(|r|r["id"]==d["id"]);
let smart=last.map(|r|field(r,"after")).unwrap_or("Not checked");
details.set_text(&format!("{}\n{}   {}\nSMART   {}\nLast operation   {}\n{}",describe(&d),notes.text(),if d["demo"]==true{"Simulation"}else if active(&d){"Active or in use • read only"}else{"Read only"},smart,last.map(|r|field(r,"start")).unwrap_or("None"),schedule(&rows,&d["id"],m as u32)));
let valid=id!="Unknown"&&field(&d,"seq")!="Unknown";apply.set_sensitive(valid);
let ready=d["demo"]==true||std::path::Path::new(job::READER).is_file()&&std::path::Path::new("/usr/bin/pkexec").is_file();
start.set_sensitive(valid&&ready);
status.set_text(if !valid{"Missing stable ID or kernel disk sequence"}else if !ready{"Install the DriveWren host reader and pkexec. Simulation is available."}else if d["demo"]!=true&&!std::path::Path::new("/usr/sbin/smartctl").exists(){"Install smartmontools for SMART health data"}else{"Ready"})}});
reload.connect_clicked({let drives=drives.clone();let status=status.clone();move |_|{
drives.remove_all();let mut data=disks().unwrap_or_else(|e|{status.set_text(&e);vec![]});
data.push(json!({"name":"demo","serial":"DEMO","model":"Practice drive","vendor":"WrenLuma","size":67108864,"tran":"virtual","rota":false,"id":"simulation","seq":"demo","demo":true}));
for d in &data{drives.append_text(&format!("{}    /    {}    /    {:.2} GB",field(d,"model"),field(d,"name"),d["size"].as_f64().unwrap_or_default()/1e9))}
list.replace(data);}});
let cancel=Arc::new(AtomicBool::new(false));
stop.connect_clicked({let cancel=cancel.clone();let status=status.clone();move |_|{cancel.store(true,Ordering::Relaxed);status.set_text("Stopping after the current read or SMART query…")}});
win.connect_close_request({let stop=stop.clone();move |_|if stop.is_sensitive(){stop.emit_clicked();glib::Propagation::Stop}else{glib::Propagation::Proceed}});
start.connect_clicked({let drives=drives.clone();let reload=reload.clone();let refresh=refresh.clone();move |b|{
let Some(d)=selected()else{return};let m=months.value_as_int() as u32;let note=notes.text().to_string();
let kind=if diagnostics.get(){"health"}else{"verify"};
let controls=[home.clone().upcast::<gtk::Widget>(),b.clone().upcast::<gtk::Widget>(),drives.clone().upcast(),reload.clone().upcast(),advanced.clone().upcast()];
for w in &controls{w.set_sensitive(false)}stop.set_sensitive(true);cancel.store(false,Ordering::Relaxed);bar.set_fraction(0.);status.set_text("Starting • waiting for authorization or SMART data…");
let (tx,rx)=mpsc::channel();let cancel=cancel.clone();let dir=dir.as_ref().clone();
std::thread::spawn(move||if let Err(e)=job::run(dir,d,kind,m,note,cancel,tx.clone()){let _=tx.send((0.,format!("Operation or report error: {e}")));});
let stop=stop.clone();let status=status.clone();let bar=bar.clone();let refresh=refresh.clone();
glib::timeout_add_local(Duration::from_millis(100),move||{
loop{match rx.try_recv(){Ok((fraction,msg))=>{bar.set_fraction(fraction);status.set_text(&msg)},Err(mpsc::TryRecvError::Empty)=>return glib::ControlFlow::Continue,Err(_)=>{let msg=status.text();let f=bar.fraction();for w in &controls{w.set_sensitive(true)}stop.set_sensitive(false);refresh();status.set_text(&msg);bar.set_fraction(f);return glib::ControlFlow::Break}}}});}});
refresh();win.present();
});
}

#[cfg(test)]
mod navigation_tests {
    use super::*;
    fn find<T: IsA<gtk::Widget> + Clone>(
        w: &gtk::Widget,
        match_fn: &impl Fn(&T) -> bool,
    ) -> Option<T> {
        if let Ok(t) = w.clone().downcast::<T>() {
            if match_fn(&t) {
                return Some(t);
            }
        }
        let mut child = w.first_child();
        while let Some(c) = child {
            if let Some(t) = find(&c, match_fn) {
                return Some(t);
            }
            child = c.next_sibling()
        }
        None
    }
    #[test]
    #[ignore = "Requires a graphical session and isolated XDG_DATA_HOME"]
    fn home_interlock() {
        let tmp = std::env::temp_dir().join(format!("dw-ui-{}", std::process::id()));
        fs::create_dir(&tmp).unwrap();
        std::env::set_var("XDG_DATA_HOME", &tmp);
        gtk::init().unwrap();
        let app = Application::builder()
            .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
            .build();
        configure(&app);
        app.register(None::<&gtk::gio::Cancellable>).unwrap();
        app.activate();
        let win = app.active_window().unwrap();
        let root = win.upcast_ref::<gtk::Widget>();
        let stack = find::<gtk::Stack>(root, &|s| s.child_by_name("home").is_some()).unwrap();
        let button = |name: &str| {
            find::<Button>(root, &|b| {
                b.label().as_deref() == Some(name)
                    || find::<Label>(b.upcast_ref(), &|l| l.text() == name).is_some()
            })
            .unwrap()
        };
        let home = button("Home");
        let cards = button("Fake Drive Detector")
            .parent()
            .unwrap()
            .downcast::<gtk::Box>()
            .unwrap();
        let adjust = find::<gtk::ScrolledWindow>(root, &|_| true)
            .unwrap()
            .hadjustment();
        adjust.set_page_size(420.);
        assert_eq!(cards.orientation(), Vertical);
        adjust.set_page_size(820.);
        assert_eq!(cards.orientation(), Horizontal);
        assert_eq!(stack.visible_child_name().as_deref(), Some("home"));
        assert!(!button("Fake Drive Detector").is_sensitive());
        button("Advanced Maintenance").emit_clicked();
        assert!(!button("Run SMART check").is_sensitive());
        assert!(
            !button("Forced rewrite • Disabled – interruption may destroy data").is_sensitive()
        );
        let picker = find::<ComboBoxText>(stack.upcast_ref(), &|_| true).unwrap();
        picker.set_active(Some(
            (picker.model().unwrap().iter_n_children(None) - 1) as u32,
        ));
        assert!(picker.active_text().unwrap().contains("/    demo"));
        button("Run SMART check").emit_clicked();
        for _ in 0..150 {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(10));
            if home.is_sensitive() {
                break;
            }
        }
        assert!(home.is_sensitive());
        let folder = tmp.join("drivewren");
        assert_eq!(history(&folder)[0]["mode"], "health");
        home.emit_clicked();
        button("Drive Refresh").emit_clicked();
        assert!(picker.active().is_none());
        let drives = find::<ComboBoxText>(stack.upcast_ref(), &|_| true).unwrap();
        drives.set_active(Some(
            (drives.model().unwrap().iter_n_children(None) - 1) as u32,
        ));
        assert!(drives.active_text().unwrap().contains("/    demo"));
        button("Start read-only scan").emit_clicked();
        assert!(!home.is_sensitive());
        app.activate();
        home.emit_clicked();
        assert_eq!(stack.visible_child_name().as_deref(), Some("maintenance"));
        button("Stop safely").emit_clicked();
        for _ in 0..100 {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(10));
            if home.is_sensitive() {
                break;
            }
        }
        assert!(home.is_sensitive());
        home.emit_clicked();
        assert_eq!(stack.visible_child_name().as_deref(), Some("home"));
        button("Drive Refresh").emit_clicked();
        app.activate();
        assert_eq!(stack.visible_child_name().as_deref(), Some("home"));
        assert_eq!(history(&folder)[0]["mode"], "verify");
        win.close();
        fs::remove_dir_all(tmp).unwrap()
    }
}
