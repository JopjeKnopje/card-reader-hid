use serde::{Deserialize, Serialize};

use hex_buffer_serde::{Hex as _, HexForm};

pub type MemberList = Vec<Member>;

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Member {
    #[serde(with = "HexForm")]
    pub uid: [u8; 4],
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MemberListToml {
    #[serde(alias = "member")]
    pub members: MemberList,
}

impl MemberListToml {
    pub fn new() -> Self {
        Self {
            members: MemberList::new(),
        }
    }
    pub fn add(&mut self, member: Member) {
        // TODO: check for duplicates
        for m in &self.members {
            if *m == member {
                return;
            }
        }
        self.members.push(member);
    }
}
