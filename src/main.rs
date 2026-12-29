use std::{
    ffi::CStr,
    io::{Read, Write},
    path::Path,
    time::Duration,
};

use pcsc::*;

use crate::userdata::{Member, MemberListToml};
mod userdata;

const CONFIG_PATH: &str = "members.toml";
fn apdu_get_id(card: &Card) -> Vec<u8> {
    // get UUID
    let apdu = b"\xFF\xCA\x00\x00\x00";
    println!("Sending APDU: {:?}", apdu);
    let mut rapdu_buf = [0; MAX_BUFFER_SIZE];
    let rapdu = match card.transmit(apdu, &mut rapdu_buf) {
        Ok(rapdu) => rapdu,
        Err(err) => {
            eprintln!("Failed to transmit APDU command to card: {}", err);
            std::process::exit(1);
        }
    };

    rapdu.to_vec()
}

fn connect_card(ctx: &Context, reader: &CStr) -> Option<Card> {
    // Connect to the card.
    match ctx.connect(reader, ShareMode::Shared, Protocols::ANY) {
        Ok(card) => Some(card),
        Err(Error::NoSmartcard) => {
            println!("A smartcard is not present in the reader.");
            None
        }
        Err(err) => {
            eprintln!("Failed to connect to card: {}", err);
            None
        }
    }
}

fn write_to_config(config_path: &str, member: &MemberListToml) {
    let path = Path::new(config_path);
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .open(path)
        .unwrap();

    let data = toml::ser::to_string(&member).unwrap();

    f.write_all(data.as_bytes()).unwrap();
}

fn read_from_config(config_path: &str) -> Option<MemberListToml> {
    let path = Path::new(config_path);
    let mut f = match std::fs::OpenOptions::new().read(true).open(path) {
        Ok(f) => f,
        Err(_) => return None,
    };

    let mut content = Vec::<u8>::new();
    let n = f.read(&mut content).unwrap();
    if n > 0 {
        toml::de::from_slice::<MemberListToml>(&content).unwrap();
    }
    None
}

fn main() {
    // Establish a PC/SC context.
    let ctx = match Context::establish(Scope::User) {
        Ok(ctx) => ctx,
        Err(err) => {
            eprintln!("Failed to establish context: {}", err);
            std::process::exit(1);
        }
    };

    // List available readers.
    let mut readers_buf = [0; 2048];
    let mut readers = match ctx.list_readers(&mut readers_buf) {
        Ok(readers) => readers,
        Err(err) => {
            eprintln!("Failed to list readers: {}", err);
            std::process::exit(1);
        }
    };

    // Use the first reader.
    let reader = match readers.next() {
        Some(reader) => reader,
        None => {
            println!("No readers are connected.");
            return;
        }
    };
    println!("Using reader: {:?}", reader);

    let mut members = read_from_config(CONFIG_PATH).unwrap_or_else(MemberListToml::new);

    loop {
        println!("waiting for card");
        if let Some(card) = connect_card(&ctx, reader) {
            let reply = apdu_get_id(&card);
            println!("APDU response: {:X?}", reply);
            let mut uid = [0u8; 4];
            uid.copy_from_slice(&reply[..4]);
            println!("UID: {:02X?}", uid);

            let x = Member {
                uid,
                name: "123".to_owned(),
            };

            members.add(x);

            write_to_config(CONFIG_PATH, &members);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[cfg(test)]
mod tests {
    use crate::userdata::MemberListToml;

    use super::*;
    const CONFIG_PATH: &str = "/tmp/test123";

    #[test]
    fn test_file_write_non_exist() {
        let m = Member {
            uid: [1, 2, 3, 4],
            name: "test user 1".to_owned(),
        };

        let mlist = MemberListToml { members: vec![m] };

        write_to_config(CONFIG_PATH, &mlist);
    }
}
