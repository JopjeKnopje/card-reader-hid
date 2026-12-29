use std::{ffi::CStr, vec};

use pcsc::*;


fn apdu_get_id(card: &Card) -> Vec<u8>{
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


    loop {
        println!("waiting for card");
        if let Some(card) = connect_card(&ctx, reader) {
            let reply = apdu_get_id(&card);
            println!("APDU response: {:X?}", reply);

        }
    }

}
