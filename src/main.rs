#![forbid(unsafe_code)]
//! sigmaos-ad — Active Directory service CLI.
//!
//! Usage:
//!   sigmaos-ad [--store <file>] init
//!   sigmaos-ad [--store <file>] domain
//!   sigmaos-ad [--store <file>] ou add <dn> <name> | ou list
//!   sigmaos-ad [--store <file>] user add <name> <display> <email> |
//!              user list | user get <username> | user search <query>
//!   sigmaos-ad [--store <file>] group add <name> [security|distribution] [global|domainlocal|universal] |
//!              group list | group get <name> | group members <name> |
//!              group add-member <group> <user> | group rm-member <group> <user>
//!   sigmaos-ad [--store <file>] computer add <name> | computer list
//!   sigmaos-ad [--store <file>] stats
//!
//! Store resolution: --store > $SIGMAOS_AD_STORE >
//! $XDG_STATE_HOME/sigmaos-ad/ad.json > ~/.local/state/sigmaos-ad/ad.json

use ad::{ADService, GroupScope, GroupType};
use std::path::PathBuf;
use std::process::ExitCode;

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_AD_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("sigmaos-ad").join("ad.json")
}

fn strip_store(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--store" {
            skip = true;
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn load(path: &std::path::Path) -> Result<ADService, String> {
    let mut svc = ADService::new();
    svc.load_from(path)
        .map_err(|e| format!("load {}: {e}", path.display()))?;
    Ok(svc)
}

fn save(svc: &ADService, path: &std::path::Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    svc.save_to(path)
        .map_err(|e| format!("save {}: {e}", path.display()))
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-ad: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-ad [--store f] init|domain|ou|user|group|computer|stats  (see header)"
    );
    std::process::exit(2);
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let path = store_path(&raw);
    let args = strip_store(&raw);
    let Some(cmd) = args.first() else { usage() };

    // `init` works on a fresh service; everything else loads existing state
    // (auto-initializing when the store is absent so first use is friendly).
    let mut svc = match load(&path) {
        Ok(s) => s,
        Err(e) => return fail(e),
    };
    let fresh = !path.exists();
    if fresh {
        svc.initialize();
    }

    let rest = &args[1..];
    let result = match cmd.as_str() {
        "init" => {
            svc = ADService::new();
            svc.initialize();
            println!("initialized domain {}", svc.domain.domain_name);
            Ok(())
        }
        "domain" => {
            let d = &svc.domain;
            println!("domain_name: {}", d.domain_name);
            println!("netbios_name: {}", d.netbios_name);
            println!("domain_sid: {}", d.domain_sid);
            println!("forest: {}", d.forest);
            println!("mode: {:?}", d.domain_mode);
            println!("controllers: {}", d.domain_controllers.join(", "));
            println!("sites: {}", d.sites.join(", "));
            Ok(())
        }
        "ou" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(dn), Some(name)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let out = svc.create_organizational_unit(dn.clone(), name.clone());
                println!("{out}");
                Ok(())
            }
            Some("list") => {
                for ou in svc.organizational_units.values() {
                    println!("{}\t{}", ou.dn, ou.cn);
                }
                Ok(())
            }
            _ => usage(),
        },
        "user" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(name), Some(display), Some(email)) =
                    (rest.get(1), rest.get(2), rest.get(3))
                else {
                    usage()
                };
                let dn = svc.create_user(name.clone(), display.clone(), email.clone());
                println!("{dn}");
                Ok(())
            }
            Some("list") => {
                for u in svc.users.values() {
                    println!(
                        "{}\t{}\t{}\t{}",
                        u.username, u.display_name, u.email, u.object.dn
                    );
                }
                Ok(())
            }
            Some("get") => {
                let Some(name) = rest.get(1) else { usage() };
                match svc.get_user_by_username(name) {
                    Some(u) => {
                        println!("username: {}", u.username);
                        println!("display: {}", u.display_name);
                        println!("email: {}", u.email);
                        println!("dn: {}", u.object.dn);
                        println!("enabled: {}", u.account_enabled);
                        println!("groups: {}", u.groups.join(", "));
                        Ok(())
                    }
                    None => Err(format!("user '{name}' not found")),
                }
            }
            Some("search") => {
                let Some(q) = rest.get(1) else { usage() };
                for u in svc.search_users(q) {
                    println!("{}\t{}", u.username, u.object.dn);
                }
                Ok(())
            }
            _ => usage(),
        },
        "group" => match rest.first().map(String::as_str) {
            Some("add") => {
                let Some(name) = rest.get(1) else { usage() };
                let gtype = match rest.get(2).map(String::as_str) {
                    Some("distribution") => GroupType::Distribution,
                    _ => GroupType::Security,
                };
                let gscope = match rest.get(3).map(String::as_str) {
                    Some("domainlocal") => GroupScope::DomainLocal,
                    Some("universal") => GroupScope::Universal,
                    _ => GroupScope::Global,
                };
                let dn = svc.create_group(name.clone(), gtype, gscope);
                println!("{dn}");
                Ok(())
            }
            Some("list") => {
                for g in svc.groups.values() {
                    println!("{}\t{:?}\t{:?}", g.group_name, g.group_type, g.group_scope);
                }
                Ok(())
            }
            Some("get") => {
                let Some(name) = rest.get(1) else { usage() };
                match svc.get_group_by_name(name) {
                    Some(g) => {
                        println!("name: {}", g.group_name);
                        println!("type: {:?}", g.group_type);
                        println!("scope: {:?}", g.group_scope);
                        println!("dn: {}", g.object.dn);
                        println!("members: {}", g.members.len());
                        Ok(())
                    }
                    None => Err(format!("group '{name}' not found")),
                }
            }
            Some("members") => {
                let Some(name) = rest.get(1) else { usage() };
                match svc.get_group_by_name(name) {
                    Some(g) => {
                        for m in &g.members {
                            println!("{m}");
                        }
                        Ok(())
                    }
                    None => Err(format!("group '{name}' not found")),
                }
            }
            Some("add-member") | Some("rm-member") => {
                let add = rest[0] == "add-member";
                let (Some(gname), Some(uname)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let Some(group) = svc.get_group_by_name(gname).map(|g| g.object.dn.clone()) else {
                    return fail(format!("group '{gname}' not found"));
                };
                let Some(user) = svc.get_user_by_username(uname).map(|u| u.object.dn.clone())
                else {
                    return fail(format!("user '{uname}' not found"));
                };
                let ok = if add {
                    svc.add_user_to_group(&user, &group)
                } else {
                    svc.remove_user_from_group(&user, &group)
                };
                if ok {
                    Ok(())
                } else {
                    Err(format!("membership change failed for {uname} in {gname}"))
                }
            }
            _ => usage(),
        },
        "computer" => match rest.first().map(String::as_str) {
            Some("add") => {
                let Some(name) = rest.get(1) else { usage() };
                let dn = svc.create_computer(name.clone());
                println!("{dn}");
                Ok(())
            }
            Some("list") => {
                for c in svc.computers.values() {
                    println!("{}\t{}", c.cn, c.dn);
                }
                Ok(())
            }
            _ => usage(),
        },
        "stats" => {
            let s = svc.get_statistics();
            println!("objects: {}", s.total_objects);
            println!("users: {}", s.total_users);
            println!("groups: {}", s.total_groups);
            println!("ous: {}", s.total_ous);
            println!("computers: {}", s.total_computers);
            Ok(())
        }
        _ => usage(),
    };

    match result {
        Ok(()) => {
            if cmd != "init" || fresh {
                if let Err(e) = save(&svc, &path) {
                    return fail(e);
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}
