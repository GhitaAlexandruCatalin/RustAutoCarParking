# Park Assist – Automated Parking System

![PMRust Lab logo](https://gitlab.cs.pub.ro/pmrust/pmrust.pages.upb.ro/-/raw/main/website/static/img/logo.svg?ref_type=heads)

This project implements an automated parking assistant on the Raspberry Pi Pico 2W (RP2350), using the Embassy async Rust ecosystem. It features motor control, ultrasonic sensing, WiFi access point creation, and a web interface for remote control of parking maneuvers.

---

## Project Structure

```txt

├── Cargo.toml
├── README.md
├── build.rs
├── cyw43-firmware
│   ├── 43439A0.bin
│   ├── 43439A0_btfw.bin
│   ├── 43439A0_clm.bin
│   ├── LICENSE-permissive-binary-license-1.0.txt
│   └── README.md
├── embassy-lab-utils
│   ├── Cargo.toml
│   └── src
│       ├── lib.rs
│       └── wifi.rs
├── memory.x
├── rust-toolchain.toml
└── src
    ├── irqs.rs
    └── main.rs
```

- `src/main.rs` contains the entire parking system logic, sensor interfacing, motor control, and web server.  
- `irqs.rs` contains the definition of the `Irqs` struct that binds the interrupt ids to their handlers.
- `embassy-lab-utils` provides WiFi AP initialization macros and network stack helpers.  
- `cyw43-firmware` holds the firmware for the onboard CYW43 WiFi chip needed for network connectivity.

---

## How to Build and Run

Make sure you have all prerequisites installed properly, as shown in the [lab tutorial](https://pmrust.pages.upb.ro/docs/acs_cc/tutorials/embassy).


This project is set up to automatically run `probe-rs` in order to flash the lab's board, you can simply run in the project's root:

```shell
cargo run
```
### Prerequisites

- Rust toolchain with embedded support ([rustup](https://rustup.rs/))  
- `probe-rs` for flashing/debugging ([probe-rs](https://probe.rs/))  
- RP2040 board (Raspberry Pi Pico 2W)

### Build

From the project root, run:

```shell
cargo build
```

### Flash

Connect your Pico W and run:

```shell
cargo run
```

### This will build and flash the firmware automatically.

---

## Software Libraries Used

| Library                | Description                                                                | Usage in Project                                            |
|------------------------|----------------------------------------------------------------------------|-------------------------------------------------------------|
| [`embassy`](https://crates.io/crates/embassy) | Async embedded framework for Rust                          | Async runtime for tasks and concurrency                      |
| [`embassy-executor`](https://crates.io/crates/embassy-executor) | Task executor for async embedded Rust                        | Runs motor control loop and web server asynchronously        |
| [`embassy-rp`](https://crates.io/crates/embassy-rp) | HAL for RP2040 microcontroller                               | GPIO, PWM, and peripheral access                             |
| [`embassy-time`](https://crates.io/crates/embassy-time) | Async timers and delay utilities                             | Task timing and delays                                       |
| [`embassy-net`](https://crates.io/crates/embassy-net) | Embedded TCP/IP stack                                        | Provides network and TCP socket support                      |
| [`smoltcp`](https://crates.io/crates/smoltcp) | Lightweight TCP/IP networking stack                          | Underlying TCP/IP implementation                             |
| [`static_cell`](https://crates.io/crates/static_cell) | Static allocation helper                                     | Allocates persistent buffers safely                          |
| [`embedded-hal`](https://crates.io/crates/embedded-hal) | Hardware Abstraction Layer                                   | Generalized peripheral interface                             |
| [`embedded-io-async`](https://crates.io/crates/embedded-io-async) | Async traits for I/O operations                              | Async read/write on TCP sockets                              |
| [`core::sync::atomic`](https://doc.rust-lang.org/core/sync/atomic/index.html) | Atomic concurrency primitives                                | Synchronization flags for task communication                 |
| [`defmt`](https://crates.io/crates/defmt), [`defmt-rtt`](https://crates.io/crates/defmt-rtt) | Efficient embedded logging                                   | Logs status and debug messages                               |
| [`panic-probe`](https://crates.io/crates/panic-probe) | Panic handler outputting logs                                | Handles panics with informative logs                         |
| [`heapless`](https://crates.io/crates/heapless) | Heapless data structures                                     | String buffers for HTTP responses                            |
| [`embassy_lab_utils`](https://github.com/UPB-PMRust/embassy-lab-utils) | WiFi and network stack initialization helpers                | Macros for WiFi AP and network stack setup                   |
| [`cyw43`](https://crates.io/crates/cyw43) | WiFi chip driver for CYW43                                   | WiFi firmware loading and driver                             |
| [`cyw43-pio`](https://crates.io/crates/cyw43-pio) | PIO-based WiFi driver support                                | Uses RP2040 PIO peripherals for WiFi                         |

---

## Main Structures and Functions

### Global Variables and Flags

- `START_SEARCHING: AtomicBool` – Indicates when to start searching for parking spots.  
- `START_PARKING: AtomicBool` – Indicates when to start the parking maneuver.  
- `PARKING_AVAILABLE: AtomicBool` – True when a suitable parking spot is detected.  
- `AUTO_MODE: AtomicBool` – When enabled, automates search and parking sequentially.

### `main` Function

- Initializes all hardware peripherals: GPIO pins for motors and ultrasonic sensors, PWM for motor speed control.  
- Sets up WiFi Access Point "Park Assist" with static IP.  
- Starts the network stack and spawns the web server async task.  
- Implements the parking state machine:  
  - Waits for `START_SEARCHING`.  
  - Drives forward and reads ultrasonic sensors.  
  - Detects parking spots using sensor thresholds.  
  - Stops the vehicle and signals availability.  
  - Waits for `START_PARKING` to execute parking.  
  - Controls motors for parking maneuvers with timed PWM commands.

### `run_web_server` Task

- Listens on TCP port 80.  
- Serves HTTP requests:  
  - `/search` – sets `START_SEARCHING`.  
  - `/park` – triggers `START_PARKING` only if a spot is available.  
  - `/auto` – enables `AUTO_MODE`, starting search and park automatically.  
  - `/status` – returns spot availability as `"true"` or `"false"`.  
  - `/` or other – serves control webpage with buttons.

---

## Web Interface

The embedded web page includes:

- **Start Searching** button — begins parking spot search.  
- **Start Parking** button — starts parking if spot is found.  
- **Auto Parking** button — automatically searches and parks sequentially.  
- Status updates dynamically via polling `/status`.

---

## Peripheral Usage Examples

- **Motors**: PWM via `Pwm::new_output_a()` and `set_duty_cycle_percent()`.  
- **Ultrasonic Sensors**: GPIO triggering with async timing for distance measurement.  
- **Timing**: `Timer::after_millis()` for task delays.  
- **Atomic Flags**: Synchronize states between async tasks safely.  
- **Networking**: `TcpSocket` for HTTP server communication.
