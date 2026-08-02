struct TcpPacket{
    packet: Packet
    previous_node: u8,
    next_node: u8,
}

#[tokio(main)]
fn main(){
    // build client
    #[router(get)]
    router("/img");
    
    // get request (L7)
    Tcp::conn(); // 3 hand shaking(done)
    let respone= get_request(); // transfer data from targeted server
    
    packet_next_node (L2)

    // packet wo waru
    // slow established conn for not closing (proxy layer)

}