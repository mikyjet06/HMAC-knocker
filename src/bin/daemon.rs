use pnet::datalink;
use pnet::datalink::Channel;
use pnet::packet::Packet;
use pnet::packet::ethernet::EthernetPacket;
use pnet::packet::ip::IpNextHeaderProtocols;
use pnet::packet::ipv4::Ipv4Packet;
use pnet::packet::tcp::TcpPacket;
use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use port_knocker::generate_sequence;

#[derive(Debug)]
enum State {
    Knocking { next: usize },
    Unlocked { next: usize },
}

fn main() {
    let ints = datalink::interfaces();

    let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let seq = generate_sequence(time);
    let mut map: HashMap<Ipv4Addr, State> = HashMap::new();
    println!("{:?}", seq);
}
/*
    let interface = ints
        .into_iter()
        .filter(|iface| iface.name == "wlan0")
        .next()
        .unwrap();

    let (_, mut rx) = match datalink::channel(&interface, Default::default()) {
        Ok(Channel::Ethernet(tx, rx)) => (tx, rx),
        Ok(_) => panic!("Nevim kamo posrals to"),
        Err(e) => panic!("Posrals to vic {}", e),
    };

    loop {
        match rx.next() {
            Ok(packet) => {
                state_machine(&packet, &seq, &mut map);
            }
            Err(e) => panic!("Fucked up bro {}", e),
        };
    }
}

fn state_machine(packet: &[u8], unlock: &Vec<u16>, map: &mut HashMap<Ipv4Addr, State>) {
    let packet = EthernetPacket::new(packet).unwrap();
    let ip_packet = Ipv4Packet::new(packet.payload()).unwrap();
    if ip_packet.get_next_level_protocol() != IpNextHeaderProtocols::Tcp {
        return;
    }

    let tcp_packet = TcpPacket::new(ip_packet.payload()).unwrap();

    if ip_packet.get_next_level_protocol() != IpNextHeaderProtocols::Tcp {
        return;
    }

    let ip_addr = ip_packet.get_source();
    let port = tcp_packet.get_destination();
    if !unlock.contains(&port) {
        return;
    }

    let ipt = iptables::new(false).unwrap();
    let rule = format!("-s {ip_addr} -p tcp --dport 22 -j ACCEPT");

    dbg!(&map);
    match map.get_mut(&ip_addr) {
        Some(State::Knocking { next }) => {
            if unlock[*next] == port {
                *next += 1;
                println!("next");
            } else {
                *next = 0;
            }
            if *next == unlock.len() {
                *map.get_mut(&ip_addr).unwrap() = State::Unlocked {
                    next: unlock.len() - 1,
                };
                let res = ipt.insert("filter", "INPUT", &rule, 1);
                println!("{res:?}");
            }
        }
        Some(State::Unlocked { next }) => {
            if unlock[*next] == port {
                if *next == 0 {
                    *map.get_mut(&ip_addr).unwrap() = State::Knocking {
                        next: 0,
                    };
                    let res = ipt.delete("filter", "INPUT", &rule);
                    println!("{res:?}");
                } else {
                    *next -= 1;
                    println!("next");
                }
            } else {
                *next = unlock.len() - 1;
            }
        }
        None => {
            if unlock[0] == port {
                map.insert(ip_addr, State::Knocking { next: 1 });
            } else {
                map.insert(ip_addr, State::Knocking { next: 0 });
            }
            dbg!(map.get(&ip_addr));
        }
    }
}
*/
