use std::fs::{create_dir_all, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use robotxt::{ALL_UAS, Robots};

fn main() -> anyhow::Result<()> {
    let assets = PathBuf::from("./assets/");
    create_dir_all(&assets)?;

    let header = r"
        Notice: The use of robots or other automated means to access the Website
        without the express permission of Website is strictly prohibited.
    ";

    let footer = r"
        Notice: If you would like to crawl this website, please email
        admin@website.com to apply for white listing.
    ";

    let txt = Robots::builder()
        .header(header)
        .group([ALL_UAS], |x| x.allow("/*"))
        .group(["Bot"], |x| x.disallow("/*").allow("/FuckYou"))
        .footer(footer)
        .to_string();

    let file = File::create(assets.join("robots.txt"))?;
    BufWriter::new(file).write_all(txt.as_bytes())?;

    Ok(())
}
