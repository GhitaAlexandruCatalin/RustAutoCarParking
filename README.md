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


# Autonomous Parking Car
A simple autonomous parking prototype using Raspberry Pi Pico 2W, Rust and Embassy.

:::info 

**Author**: Ghita Alexandru-Catalin \
**GitHub Project Link**: https://github.com/UPB-PMRust-Students/project-GhitaAlexandruCatalin

:::

## Description

This project builds a small autonomous parking car, using Raspberry Pi Pico 2W programmed in Rust with Embassy. The car uses three ultrasonic sensors to detect a parking space and automatically perform a parking maneuver using tank steering. A simple web interface on the Pico 2W shows the parking status and allows the user to confirm the parking if needed.

## Motivation

I chose this project because I wanted to understand how automated parking systems work, like the one in my Renault 2024. I noticed the real system sometimes struggles, so I decided to create a basic prototype to see how parking detection and control could be implemented with simple sensors and motors. I also wanted to practice using Rust in embedded systems.

## Architecture 

The system is made up of a Raspberry Pi Pico 2W that runs all the logic. It reads data from three ultrasonic sensors:

one at the front-center (to detect obstacles ahead),

one at the right-front (to detect the start of a parking space),

one at the right-rear (to detect the end of the parking space).

The Pico 2W also controls the two motors (using tank steering) through a TB6612FNG driver. It hosts a simple web interface that shows if a parking space was found and allows the user to press a button to start parking.

When a space is detected, the car either starts parking automatically or waits for confirmation through the web interface. The parking maneuver is done by reversing with tank steering.

![Architecture](./assets/SchemaDesenV2.webp)

## Log

<!-- write your progress here every week -->

### Week 5 - 11 May
Built the car and developed stable automatic parking algorithm with PWM motor control and sensor-based logic.
### Week 12 - 18 May
Calibrated the parking stages duration (to make sure the car parks as good as possible), integrated Wi-Fi support and added web interface plan with special parking maneuver detection.
### Week 19 - 25 May
Created the web page and the server on the Pico to control the maneuvres of the car (Start searching, Start parking, Auto parking)

## Hardware

The car is built on a 2-wheel drive chassis from a robot kit. It uses two DC motors controlled by a TB6612FNG motor driver. Three ultrasonic sensors (2x HC-SR04 and 1x HC-SR04+) are used to detect obstacles and parking space. A Raspberry Pi Pico 2W runs the control program. Power is provided by 4x AA batteries in a holder with a switch.
![HardwareLeft](./assets/hardware1.webp)
![HardwareRight](./assets/hardware2.webp)

### Schematics

![Schematic](./assets/kicadscheme.svg)

This is the kicad schematic.

### Bill of Materials

<!-- Fill out this table with all the hardware components that you might need.

The format is 
```
| [Device](link://to/device) | This is used ... | [price](link://to/store) |

```

-->

| Device | Usage | Price |
|--------|--------|-------|
| [Raspberry Pi Pico 2W](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html) | The microcontroller | [39 RON](https://www.optimusdigital.ro/ro/placi-raspberry-pi/13327-raspberry-pi-pico-2-w.html?gad_source=1&gbraid=0AAAAADv-p3BYbmtR0U4AB0vh3IzVtnhct&gclid=Cj0KCQjw2tHABhCiARIsANZzDWpC5jvEeQu1M-4aPsGLz0h_VUH-1oeoOhxuRTAuJpaxGS73j50IQKQaAkviEALw_wcB) |
| [Raspberry Pi Pico Debug probe](https://www.raspberrypi.com/documentation/microcontrollers/debug-probe.html) | Pico Debug Probe | [66 RON](https://www.optimusdigital.ro/en/accesories/12777-raspberry-pi-debug-probe.html?srsltid=AfmBOoriZm_41cmeLX01a0sdURol6ev5VejcC2lXUkNHwUqBqNHQ_65P) |
| TB6612FNG Motor Driver | Controls the 2 DC motors | [25 RON](https://www.optimusdigital.ro/en/brushed-motor-drivers/134-tb6612fng-dual-motor-driver-1-a.html?srsltid=AfmBOopWC9QhXQGhkdyAoanCFfS1Ff9P7OcWpEeUpdFsgRCiG0OFlHFi) |
| 2 DC Motors + 3 wheels chassis + 4 AA battery holder + battery switch | The motors that power the car | [50 RON](https://www.optimusdigital.ro/en/robot-kits/140-robot-chasis-2-motors.html?search_query=Robot+Kit+%282+Motors%29%09&results=67) |
| Breadboard+Wires+Resistors+Power supply | Used to connect the devices together | [~25 RON (included in a kit)](https://www.optimusdigital.ro/en/optimus-digital-kits/7356-kit-wireless-super-starter-cu-esp8266.html?search_query=kit&results=456) |
| 2x HC-SR04 Distance sensors | Used to measure the distance from the car to the wall | [6 RON](https://www.optimusdigital.ro/en/ultrasonic-sensors/9-hc-sr04-ultrasonic-sensor.html?search_query=sr04&results=20) |
| HC-SR04+ Distance sensor | Used to measure the distance from the car to the wall | [15 RON](https://www.optimusdigital.ro/en/ultrasonic-sensors/2328-senzor-ultrasonic-de-distana-hc-sr04-compatibil-33-v-i-5-v.html?search_query=sr04&results=20) |
| Holding brackets for the distance sensors | Used to keep the sensors in a good position for the parking manoeuvre | [2RON](https://www.optimusdigital.ro/en/holders-and-mounting-accessories/7102-mounting-bracked-for-hc-sr04-ultrasonic-sensor-blue.html?search_query=sr04&results=20) |

## Software

| Library | Description | Usage |
|---------|-------------|-------|
| [`embassy`](https://crates.io/crates/embassy) | Asynchronous embedded framework | Base for writing async embedded code |
| [`embassy-executor`](https://crates.io/crates/embassy-executor) | Async task executor | Runs async tasks like motor control and sensor reading |
| [`embassy-rp`](https://crates.io/crates/embassy-rp) | Embassy HAL for RP2040 | Access to GPIO, PWM, timers and peripherals on Pico 2W |
| [`embassy-time`](https://crates.io/crates/embassy-time) | Asynchronous time management | Provides delays and timers for task synchronization |
| [`embassy-net`](https://crates.io/crates/embassy-net) | Embedded networking stack | Enables Wi-Fi and TCP/Web server on the Pico W |
| [`smoltcp`](https://crates.io/crates/smoltcp) | Lightweight TCP/IP stack | Manages TCP connections for the web server |
| [`static_cell`](https://crates.io/crates/static_cell) | Static memory allocator | Safe global resource allocation (e.g., networking stack) |
| [`embedded-hal`](https://crates.io/crates/embedded-hal) | Hardware Abstraction Layer | Abstract interface for motors, sensors and peripherals |
| [`embedded_io_async`](https://crates.io/crates/embedded-io-async) | Async traits for I/O operations | Used for async socket read/write operations |
| [`core::sync::atomic`](https://doc.rust-lang.org/core/sync/atomic/index.html) | Atomic types for concurrency | Safe flag sharing between web server and parking logic |
| [`defmt`](https://crates.io/crates/defmt), [`defmt-rtt`](https://crates.io/crates/defmt-rtt) | Efficient embedded logging | Low-overhead logging for debugging |
| [`panic-probe`](https://crates.io/crates/panic-probe) | Panic handler for no_std | Lightweight handler for crash diagnostics |
| [`heapless`](https://crates.io/crates/heapless) | Heap-free data structures | Useful for HTTP response buffers and internal strings |
| [`embassy_lab_utils`](https://github.com/UPB-PMRust/embassy-lab-utils) | Wi-Fi and network stack initialization helpers | Provides `init_wifi!()` and `init_network_stack()` macros |


## Links

<!-- Add a few links that inspired you and that you think you will use for your project -->

1. [YouTube link with the working project](https://www.youtube.com/watch?v=kilFwHMVLwo)
2. [Real life inspiration](https://newatlas.com/how-self-parking-works/46684/)
3. [Arduino model](https://youtu.be/IpaVJD0ne1I?si=TsgtYaTl4377ByxE)

