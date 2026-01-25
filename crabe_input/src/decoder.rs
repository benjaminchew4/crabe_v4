enum Message {
    SslVision(SslVisionPacket),
    Referee(SslReferee)
}

pub fn decoder_thread(rx: Receiver<TransportEvent>, tx: Sender<InputEvent>) {

}

fn decode(raw: TransportEvent) {

}

fn map_message(msg: Message) -> InputEvent {

}