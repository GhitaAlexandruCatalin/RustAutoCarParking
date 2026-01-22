#![no_std]
#![no_main]

use defmt::*;
use defmt_rtt as _;
use panic_probe as _;

use core::sync::atomic::{AtomicBool, Ordering};
use embedded_io_async::Write;
use embassy_executor::Spawner;
use embassy_net::{
    Config, Stack, StackResources, Ipv4Address, Ipv4Cidr, StaticConfigV4, tcp::TcpSocket
};
use embassy_rp::gpio::{Level, Output, Input, Pull};
use embassy_rp::pwm::{Config as PwmConfig, Pwm, SetDutyCycle};
use embassy_time::{Timer, Duration};
use static_cell::StaticCell;
use heapless::{Vec, String};

use embassy_lab_utils::{init_wifi, init_network_stack};

static STACK_RESOURCES: StaticCell<StackResources<4>> = StaticCell::new();
static RX_BUF: StaticCell<[u8; 1024]> = StaticCell::new();
static TX_BUF: StaticCell<[u8; 1024]> = StaticCell::new();

static START_SEARCHING: AtomicBool = AtomicBool::new(false);
static START_PARKING: AtomicBool = AtomicBool::new(false);
static PARKING_AVAILABLE: AtomicBool = AtomicBool::new(false);
static AUTO_MODE: AtomicBool = AtomicBool::new(false);
#[embassy_executor::main]
async fn main(spawner: Spawner) {
    info!("Sistem parcare automata – control web");

    let p = embassy_rp::init(Default::default());

    let (wifi_device, mut controller) = init_wifi!(&spawner, p).await;
    controller.start_ap_open("Park Assist", 6).await;
    info!("Access Point 'Park Assist' started");

    let config = Config::ipv4_static(StaticConfigV4 {
        address: Ipv4Cidr::new(Ipv4Address::new(192, 168, 4, 1), 24),
        gateway: Some(Ipv4Address::new(192, 168, 4, 1)),
        dns_servers: Vec::new(),
    });

    let stack = init_network_stack::<4>(&spawner, wifi_device, &STACK_RESOURCES, config);
    let rx = RX_BUF.init([0; 1024]);
    let tx = TX_BUF.init([0; 1024]);

    spawner.spawn(run_web_server(stack, rx, tx)).unwrap();

    let _stby = Output::new(p.PIN_15, Level::High);
    let mut a1 = Output::new(p.PIN_2, Level::High);
    let mut a2 = Output::new(p.PIN_3, Level::Low);
    let mut b1 = Output::new(p.PIN_4, Level::High);
    let mut b2 = Output::new(p.PIN_5, Level::Low);

    let mut pwm_a = Pwm::new_output_a(p.PWM_SLICE6, p.PIN_28, PwmConfig::default());
    pwm_a.set_duty_cycle_percent(0).unwrap();
    let mut pwm_b = Pwm::new_output_b(p.PWM_SLICE5, p.PIN_27, PwmConfig::default());
    pwm_b.set_duty_cycle_percent(0).unwrap();

    let mut trig_r_front = Output::new(p.PIN_18, Level::Low);
    let echo_r_front = Input::new(p.PIN_19, Pull::None);
    let mut trig_r_back = Output::new(p.PIN_20, Level::Low);
    let echo_r_back = Input::new(p.PIN_21, Pull::None);
    let mut trig_front = Output::new(p.PIN_16, Level::Low);
    let echo_front = Input::new(p.PIN_17, Pull::None);

    let mut etapa = 0;
    loop {
        if !START_SEARCHING.load(Ordering::Relaxed) {
            Timer::after_millis(150).await;
            continue;
        }

        a1.set_high(); a2.set_low(); pwm_a.set_duty_cycle_percent(55).unwrap();
        b1.set_high(); b2.set_low(); pwm_b.set_duty_cycle_percent(55).unwrap();

        let right_f = read_distance_cm(&mut trig_r_front, &echo_r_front).await;
        let right_b = read_distance_cm(&mut trig_r_back, &echo_r_back).await;

        info!("Dreapta Fata: {} cm | Dreapta Spate: {} cm | Etapa: {}", right_f, right_b, etapa);

        match etapa {
            0 => if right_f > 15 { etapa = 1; },
            1 => {
                if right_b > 15 { etapa = 2; }
                else if right_f <= 15 { etapa = 0; }
            }
            2 => {
                if right_f <= 15 && right_b <= 15 {
                    info!("Loc de parcare detectat!");

                    START_SEARCHING.store(false, Ordering::Relaxed);
                    PARKING_AVAILABLE.store(true, Ordering::Relaxed);

                    pwm_a.set_duty_cycle_percent(0).unwrap();
                    pwm_b.set_duty_cycle_percent(0).unwrap();
                    a1.set_low(); a2.set_low(); b1.set_low(); b2.set_low();

                    if AUTO_MODE.load(Ordering::Relaxed) {
                        info!("AUTO MODE activ – astept 1s si pornesc parcarea...");
                        Timer::after_millis(1000).await;
                        START_PARKING.store(true, Ordering::Relaxed);
                        AUTO_MODE.store(false, Ordering::Relaxed);
                    }

                    info!("Astept apasarea butonului Start Parking...");
                    while !START_PARKING.load(Ordering::Relaxed) {
                        Timer::after_millis(300).await;
                    }

                    PARKING_AVAILABLE.store(false, Ordering::Relaxed);
                    let dist_f = read_distance_cm(&mut trig_r_front, &echo_r_front).await;
                    let d = dist_f as f32;

                    let mut durata_init_spate = (250.0 - d * 2.5).max(100.0);
                    if dist_f < 5 { durata_init_spate += 130.0; }
                    if dist_f > 20 { durata_init_spate += 100.0; }

                    let durata_rotire = 400.0 + d * 15.0;
                    let durata_redresare = 350.0 + d * 13.0;

                    let mut durata_spate_drept = 500.0 + d * 50.0;
                    if dist_f < 7 {
                        durata_spate_drept -= 50.0;
                    } else if dist_f > 15 {
                        durata_spate_drept += 100.0;
                    }

                    info!(
                        "Durate: inițial {}ms | rotire {}ms | spate {}ms | redresare {}ms",
                        durata_init_spate as u32,
                        durata_rotire as u32,
                        durata_spate_drept as u32,
                        durata_redresare as u32
                    );

                    pwm_a.set_duty_cycle_percent(0).unwrap();
                    pwm_b.set_duty_cycle_percent(0).unwrap();
                    a1.set_low(); a2.set_low(); b1.set_low(); b2.set_low();
                    Timer::after_millis(1000).await;

                    a1.set_low(); a2.set_high(); pwm_a.set_duty_cycle_percent(55).unwrap();
                    b1.set_low(); b2.set_high(); pwm_b.set_duty_cycle_percent(55).unwrap();
                    Timer::after_millis(durata_init_spate as u64).await;
                    a1.set_low(); a2.set_low(); pwm_a.set_duty_cycle_percent(0).unwrap();
                    b1.set_low(); b2.set_low(); pwm_b.set_duty_cycle_percent(0).unwrap();
                    Timer::after_millis(1000).await;

                    a1.set_low(); a2.set_low(); pwm_a.set_duty_cycle_percent(0).unwrap();
                    b1.set_low(); b2.set_high(); pwm_b.set_duty_cycle_percent(60).unwrap();
                    Timer::after_millis(durata_rotire as u64).await;

                    a1.set_low(); a2.set_low(); pwm_a.set_duty_cycle_percent(0).unwrap();
                    b1.set_low(); b2.set_low(); pwm_b.set_duty_cycle_percent(0).unwrap();
                    Timer::after_millis(1000).await;

                    a1.set_low(); a2.set_high(); pwm_a.set_duty_cycle_percent(55).unwrap();
                    b1.set_low(); b2.set_high(); pwm_b.set_duty_cycle_percent(55).unwrap();
                    Timer::after_millis(durata_spate_drept as u64).await;

                    a1.set_low(); a2.set_low(); pwm_a.set_duty_cycle_percent(0).unwrap();
                    b1.set_low(); b2.set_low(); pwm_b.set_duty_cycle_percent(0).unwrap();
                    Timer::after_millis(1000).await;

                    a1.set_low(); a2.set_high(); pwm_a.set_duty_cycle_percent(60).unwrap();
                    b1.set_low(); b2.set_low(); pwm_b.set_duty_cycle_percent(0).unwrap();
                    Timer::after_millis(durata_redresare as u64).await;

                    a1.set_low(); a2.set_low(); pwm_a.set_duty_cycle_percent(0).unwrap();
                    b1.set_low(); b2.set_low(); pwm_b.set_duty_cycle_percent(0).unwrap();
                    Timer::after_millis(1000).await;

                    let mut dist_fata = read_distance_cm(&mut trig_front, &echo_front).await;
                    while dist_fata > 5 {
                        info!("Avans: obstacolul e la {} cm", dist_fata);
                        a1.set_high(); a2.set_low(); pwm_a.set_duty_cycle_percent(55).unwrap();
                        b1.set_high(); b2.set_low(); pwm_b.set_duty_cycle_percent(55).unwrap();

                        Timer::after_millis(150).await;

                        a1.set_low(); a2.set_low(); pwm_a.set_duty_cycle_percent(0).unwrap();
                        b1.set_low(); b2.set_low(); pwm_b.set_duty_cycle_percent(0).unwrap();

                        Timer::after_millis(300).await;
                        dist_fata = read_distance_cm(&mut trig_front, &echo_front).await;
                    }

                    info!("Parcare completa si aliniere finala.");
                    etapa = 0;
                    START_PARKING.store(false, Ordering::Relaxed);
                }
            }
            _ => {}
        }

        Timer::after_millis(150).await;
    }
}
async fn read_distance_cm(trig: &mut Output<'_>, echo: &Input<'_>) -> u32 {
    trig.set_low();
    Timer::after_micros(2).await;
    trig.set_high();
    Timer::after_micros(10).await;
    trig.set_low();

    let mut timeout: u32 = 30000;
    while echo.is_low() {
        timeout = timeout.saturating_sub(1);
        if timeout == 0 {
            return 0;
        }
    }

    let mut count = 0;
    while echo.is_high() {
        count += 1;
        if count > 30000 {
            return 0;
        }
    }

    (count / 58) as u32
}
#[embassy_executor::task]
async fn run_web_server(
    stack: Stack<'static>,
    rx: &'static mut [u8; 1024],
    tx: &'static mut [u8; 1024],
) {
    loop {
        let mut socket = TcpSocket::new(stack, rx, tx);

        info!("Waiting for connection on port 80...");
        if socket.accept(80).await.is_err() {
            continue;
        }

        let mut buf = [0u8; 256];
        let n = match socket.read(&mut buf).await {
            Ok(n) => n,
            Err(_) => {
                let _ = socket.close();
                continue;
            }
        };

        let request = core::str::from_utf8(&buf[..n]).unwrap_or_default();
        info!("Received request: {}", request);

        let response: String<2048> = if request.starts_with("GET /search") {
            info!("SEARCH button pressed.");
            START_SEARCHING.store(true, Ordering::Relaxed);
            START_PARKING.store(false, Ordering::Relaxed);
            AUTO_MODE.store(false, Ordering::Relaxed);
            PARKING_AVAILABLE.store(false, Ordering::Relaxed);
            let mut s = String::<2048>::new();
            let _ = s.push_str(RESPONSE_SEARCH);
            s
        } else if request.starts_with("GET /park") {
            info!("PARK button pressed.");
            if PARKING_AVAILABLE.load(Ordering::Relaxed) {
                START_PARKING.store(true, Ordering::Relaxed);
            } else {
                info!("PARK command ignored — no parking spot available.");
            }
            let mut s = String::<2048>::new();
            let _ = s.push_str(RESPONSE_PARK);
            s
        } else if request.starts_with("GET /auto") {
            info!("AUTO PARKING button pressed.");
            START_SEARCHING.store(true, Ordering::Relaxed);
            START_PARKING.store(false, Ordering::Relaxed);
            AUTO_MODE.store(true, Ordering::Relaxed);
            PARKING_AVAILABLE.store(false, Ordering::Relaxed);
            let mut s = String::<2048>::new();
            let _ = s.push_str(RESPONSE_AUTO);
            s
        } else {
            build_html_response()
        };

        let _ = socket.write_all(response.as_bytes()).await;
        let _ = socket.flush().await;
        let _ = socket.close();

        Timer::after(Duration::from_millis(200)).await;
    }
}

fn build_html_response() -> String<2048> {
    let park_button_html = r#"<button class="button" onclick="fetch('/park')">Start Parking</button>"#;
    let auto_button_html = r#"<button class="button" onclick="fetch('/auto')">Auto Parking</button>"#;

    let mut html_body = String::<2048>::new();
    let _ = core::fmt::Write::write_fmt(
        &mut html_body,
        format_args!(r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <title>Park Assist</title>
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <style>
    body {{
      margin: 0;
      font-family: Arial, sans-serif;
      background-color: #003366;
      color: #fff;
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      min-height: 100vh;
      text-align: center;
    }}
    h1 {{
      font-size: 3em;
      margin-bottom: 1em;
      color: #ffeb3b;
    }}
    .button-container {{
      display: flex;
      flex-direction: column;
      gap: 20px;
      width: 80%;
      max-width: 300px;
    }}
    .button {{
      padding: 20px;
      font-size: 1.5em;
      font-weight: bold;
      border: none;
      border-radius: 999px;
      color: #003366;
      background-color: #ffeb3b;
      transition: background-color 0.3s ease;
    }}
    .button:hover:not(:disabled) {{
      background-color: #fdd835;
    }}
  </style>
</head>
<body>
  <h1>Park Assist</h1>
  <div class="button-container">
    <button class="button" onclick="fetch('/search')">Start Searching</button>
    {park_button}
    {auto_button}
  </div>
</body>
</html>"#,
        park_button = park_button_html,
        auto_button = auto_button_html,
    ));

    let mut full = String::<2048>::new();
    let _ = core::fmt::Write::write_fmt(
        &mut full,
        format_args!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            html_body.len(),
            html_body
        ),
    );

    full
}

const RESPONSE_SEARCH: &str = concat!(
    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\n",
    "Cautare loc de parcare in curs..."
);

const RESPONSE_PARK: &str = concat!(
    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\n",
    "Manevra de parcare automata pornita."
);

const RESPONSE_AUTO: &str = concat!(
    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\n",
    "Auto Parking initiated."
);