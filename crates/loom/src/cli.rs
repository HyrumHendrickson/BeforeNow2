use crate::{passages, picture, report};
use std::io::Read;
use world::{Biome, Cmd, End, Item, Kind, Level, Power, Tile};

const HELP: &str = "\
loom - the Before Now 2 level editor

  loom                              choose a level, and edit it in a window
  loom edit FILE                    edit that level in a window
  loom list                         every level, with its size and country
  loom new FILE W H [NAME...]       start an empty level
  loom show FILE [X Y W H]          print the map with rulers
  loom check FILE                   find mistakes and places nobody can reach
  loom do FILE EDIT...              make one edit
  loom run FILE < SCRIPT            make many edits, all or none
  loom render FILE OUT.png [X Y W H] [grid] [bright]
                                    paint it exactly as the game would, or with a
                                    grid, or with dark places as if by day
  loom rooms                        where every well leads, where every find is, and what is amiss
  loom link ROOM WELL ROOM WATERFALL
                                    join them, as in: loom link meadow b fen a
  loom unlink ROOM WELL             close a passage
  loom sprites OUT.png              paint every sprite on one sheet

Edits:
";

pub fn load(path: &str) -> Result<Level, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Level::parse(&text).map_err(|e| format!("{path}: {e}"))
}

/// Writes beside the file first, so a crash can never leave half a level.
pub fn save(path: &str, lv: &Level) -> Result<(), String> {
    let part = format!("{path}.part");
    std::fs::write(&part, lv.to_text()).and_then(|_| std::fs::rename(&part, path)).map_err(|e| format!("{path}: {e}"))
}

pub fn run(args: &[&str]) -> Result<(), String> {
    match args {
        ["new", path, w, h, name @ ..] => {
            if std::path::Path::new(path).exists() {
                return Err(format!("{path} already exists"));
            }
            let mut lv = Level::new("untitled", 1, 1);
            Cmd::parse(&format!("resize {w} {h}"))?.apply(&mut lv)?;
            if !name.is_empty() {
                lv.name = name.join(" ");
            }
            save(path, &lv)?;
            println!("created {path}");
        }
        ["list"] => {
            for b in stage::shelf() {
                let place = b.path.map_or(b.file, |p| p.to_string_lossy().into_owned());
                match b.level {
                    Ok(lv) => println!("{place}  {}  {} x {}  {}", lv.name, lv.w, lv.h, lv.biome.name()),
                    Err(e) => println!("{place}  cannot be read: {e}"),
                }
            }
        }
        ["show", path, area @ ..] => print!("{}", report::map(&load(path)?, rect(area)?)),
        ["check", path] => {
            let lv = load(path)?;
            report::gated(&lv).iter().for_each(|g| println!("note: {g}"));
            let found = report::check(&lv);
            found.iter().for_each(|f| println!("{}", f.text));
            if !found.is_empty() {
                return Err(format!("{} to fix", found.len()));
            }
            println!("ok");
        }
        ["do", path, edit @ ..] if !edit.is_empty() => edit_file(path, &edit.join(" "))?,
        ["run", path] => {
            let mut script = String::new();
            std::io::stdin().read_to_string(&mut script).map_err(|e| e.to_string())?;
            edit_file(path, &script)?;
        }
        ["render", path, out, rest @ ..] => {
            let mut rest = rest.to_vec();
            let mut said = |word: &str| {
                let before = rest.len();
                rest.retain(|w| *w != word);
                rest.len() != before
            };
            let how = picture::How { grid: said("grid"), bright: said("bright") };
            picture::level(&load(path)?, rect(&rest)?, how, out)?;
            println!("wrote {out}");
        }
        ["rooms"] => {
            let (books, links) = (stage::shelf(), stage::load_links()?);
            passages::describe(&books, &links).iter().for_each(|l| println!("{l}"));
            passages::finds(&books).iter().for_each(|l| println!("{l}"));
            let faults = passages::faults(&books, &links);
            faults.iter().for_each(|f| println!("{f}"));
            if !faults.is_empty() {
                return Err(format!("{} to fix", faults.len()));
            }
        }
        ["link", room, way, room2, way2] => {
            let end = |r: &str, d: &str| End::parse(r, d).ok_or(format!("`{d}` is not a letter, a to z"));
            let (a, b) = (end(room, way)?, end(room2, way2)?);
            println!("{a} > {b}");
            passages::join(&stage::shelf(), a, b)?;
        }
        ["unlink", room, way] => {
            let end = End::parse(room, way).ok_or(format!("`{way}` is not a letter, a to z"))?;
            passages::part(&end)?;
            println!("closed {end}");
        }
        ["sprites", out] => {
            picture::sprites(out)?;
            println!("wrote {out}");
        }
        ["help" | "--help" | "-h"] => {
            println!("{HELP}{}\n", Cmd::HELP);
            println!("Tiles: {}", Tile::ALL.map(|t| format!("{} `{}`", t.name(), t.glyph())).join(", "));
            println!("Kinds: {}", Kind::ALL.map(Kind::name).join(", "));
            println!("Backgrounds: {}", Biome::ALL.map(Biome::name).join(", "));
            println!("Items: {}", Item::ALL.map(Item::name).join(", "));
            println!("Ghosts: {}", Power::ALL.map(Power::name).join(", "));
            println!("Coordinates are tiles from the top left, starting at 0 0.");
        }
        _ => return Err(format!("cannot understand `loom {}`; try `loom help`", args.join(" "))),
    }
    Ok(())
}

/// Blank lines and `# comments` are skipped. Nothing is saved on failure.
fn edit_file(path: &str, script: &str) -> Result<(), String> {
    let mut lv = load(path)?;
    let mut count = 0;
    for (i, line) in script.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        Cmd::parse(line)
            .and_then(|c| c.apply(&mut lv))
            .map_err(|e| format!("edit {}: {e}\nnothing was saved", i + 1))?;
        count += 1;
    }
    save(path, &lv)?;
    println!("made {count} edit{}", if count == 1 { "" } else { "s" });
    Ok(())
}

fn rect(words: &[&str]) -> Result<Option<[i32; 4]>, String> {
    if words.is_empty() {
        return Ok(None);
    }
    let v: Vec<i32> = words.iter().filter_map(|w| w.parse().ok()).collect();
    match v[..] {
        [x, y, w, h] if words.len() == 4 && w > 0 && h > 0 => Ok(Some([x, y, w, h])),
        _ => Err("an area is four whole numbers: X Y W H".into()),
    }
}
