use drogue_device_mayhem::rak811::{Buffer, EventCode, Response};

fn feed(input: &[u8]) -> Vec<Response> {
    let mut b = Buffer::new();
    for c in input {
        b.write(*c).unwrap();
    }
    let mut out = Vec::new();
    loop {
        match b.parse() {
            Ok(Response::None) | Err(()) => break,
            Ok(r) => out.push(r),
        }
    }
    out
}

#[test]
fn ok() {
    let r = feed(b"OK\r\n");
    assert_eq!(r.len(), 1);
    assert!(matches!(r[0], Response::Ok));
}

#[test]
fn error_codes() {
    assert!(matches!(feed(b"ERROR-12\r\n")[0], Response::Error(-12)));
    assert!(matches!(feed(b"ERROR5\r\n")[0], Response::Error(5)));
}

#[test]
fn firmware_info() {
    match &feed(b"OK1.2.3.4\r\n")[0] {
        Response::FirmwareInfo(f) => assert_eq!((f.major, f.minor, f.patch, f.build), (1, 2, 3, 4)),
        r => panic!("unexpected {:?}", r),
    }
}

#[test]
fn status() {
    match &feed(b"OK1,2,3,4,5,-60,70\r\n")[0] {
        Response::Status { tx_ok, tx_err, rx_ok, rx_timeout, rx_err, rssi, snr } => {
            assert_eq!((*tx_ok, *tx_err, *rx_ok, *rx_timeout, *rx_err, *rssi, *snr), (1, 2, 3, 4, 5, -60, 70));
        }
        r => panic!("unexpected {:?}", r),
    }
}

#[test]
fn recv() {
    match &feed(b"at+recv=0,7,3abc\r\n")[0] {
        Response::Recv(code, port, len, data) => {
            assert_eq!(*code, EventCode::RecvData);
            assert_eq!((*port, *len), (7, 3));
            assert_eq!(&data.unwrap()[..3], b"abc");
        }
        r => panic!("unexpected {:?}", r),
    }
}

#[test]
fn remainder_is_reparsed() {
    let r = feed(b"OK\r\nERROR3\r\nOK1.0.0.1\r\n");
    assert_eq!(r.len(), 3);
    assert!(matches!(r[0], Response::Ok));
    assert!(matches!(r[1], Response::Error(3)));
    assert!(matches!(r[2], Response::FirmwareInfo(_)));
}

#[test]
fn garbage_yields_nothing() {
    assert!(feed(b"hello world\r\n").is_empty());
}
