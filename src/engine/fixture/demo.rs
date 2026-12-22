//! Invented games to look at the window with, because pictures of it must not show real ones.

use super::*;
use nca::{NcaSpec, SectionSpec};

fn noise(size: usize, seed: u32) -> Vec<u8> {
    let mut state = seed | 1;
    let next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as u8
    };
    std::iter::repeat_with(next).take(size).collect()
}

fn game(id: u64, name: &str, version: &str, romfs: &[(&str, &[u8])]) -> TitleSpec {
    let nacp = nacp(name, version);
    let icon = include_bytes!("../../../assets/icon.png");
    let control: [(&str, &[u8]); 2] = [("/control.nacp", &nacp), ("/icon_AmericanEnglish.dat", icon)];
    let npdm = npdm(id);
    let exefs = SectionSpec::pfs0(&[("main", &nso(1)), ("main.npdm", &npdm)]);
    let program = NcaSpec::new(0, id, vec![exefs, SectionSpec::romfs(romfs)]);
    let ncas = vec![program, NcaSpec::new(2, id, vec![SectionSpec::romfs(&control)])];
    TitleSpec { kind: 0x80, id, version: 0, ncas }
}

/// Writes keys and packages into the folder that `CARTLIFT_DEMO` names.
#[test]
#[ignore = "only for looking at the window"]
fn write_demo_files() {
    let folder = std::path::PathBuf::from(std::env::var_os("CARTLIFT_DEMO").expect("CARTLIFT_DEMO names a folder"));
    std::fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, data: &[u8]| std::fs::write(folder.join(name), data).unwrap();
    write("prod.keys", prod_keys_text().as_bytes());
    let big: Vec<Vec<u8>> = (0..6).map(|i| noise(48 << 20, i + 7)).collect();
    let names: Vec<String> = (0..big.len()).map(|i| format!("/levels/world-{i}.bin")).collect();
    let mut files: Vec<(&str, &[u8])> = names.iter().map(String::as_str).zip(big.iter().map(Vec::as_slice)).collect();
    files.push(("/hello.txt", b"hello"));
    let main = game(GAME, "Paper Lanterns", "1.0.0", &files);
    let update = |version: u32| {
        let small: Vec<(&str, &[u8])> = vec![("/hello.txt", b"hello again, this is new"), ("/a.bin", &big[0][..5000])];
        let mut title = TitleSpec::update(&main, version, &small);
        title.ncas[1] = game(GAME, "Paper Lanterns", &format!("1.{}.0", version >> 16), &[]).ncas.remove(1);
        title
    };
    let dlc = |number, size| TitleSpec::dlc(GAME + 0x1000 + number, 0, &[("/extra.bin", &big[1][..size])]);
    write(
        "Paper Lanterns [update 2 and DLC].nsp",
        &pfs0(&joined(&[&update(0x20000).encrypted_for(9, false), &dlc(1, 9000), &dlc(2, 70_000)])),
    );
    write("Paper Lanterns [update 1].nsp", &pfs0(&update(0x10000).files()));
    write("Paper Lanterns [base].nsp", &pfs0(&main.encrypted_for(8, true).files()));
    let other =
        game(0x0100_5555_0000_4000, "A Very Long Name for a Small Game about Gardening, Tea and the Weather", "2.3.1", &[("/a", b"x")]);
    write("Garden.xci", &xci(&other.files()));
    write("Not a game.nsp", b"this is something else entirely");
    let mut damaged = pfs0(&other.files());
    damaged.truncate(damaged.len() / 3);
    write("Damaged download with a rather long file name that has to be cut off somewhere [v1.0.0].nsp", &damaged);
    let mut locked = game(0x0100_7777_0000_6000, "From the Future", "1.0.0", &[("/a", b"x")]);
    locked.ncas[0].generation = 21;
    write("From the Future.nsp", &pfs0(&locked.files()));
    let mut unsafe_names = game(0x0100_8888_0000_8000, "Odd Names", "1.0.0", &[]);
    let odd: Vec<String> = (0..30).map(|i| format!("/odd:{i}")).chain(["/fine".into()]).collect();
    let odd: Vec<(&str, &[u8])> = odd.iter().map(|name| (name.as_str(), &b"x"[..])).collect();
    unsafe_names.ncas[0].sections[1] = SectionSpec::romfs(&odd);
    write("Odd Names.nsp", &pfs0(&unsafe_names.files()));
}
