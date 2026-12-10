# RPanel

[Português](README.md) | [English](README.en.md)

**System resource monitoring and process management for Linux.**

RPanel is a desktop application developed to monitor system resources and manage running processes. It provides detailed information about hardware, the operating system, and resource usage through a graphical interface.

Built with Rust, React, and Tauri 2, the project aims to provide a lightweight, functional monitoring tool integrated with the Linux environment.

## Features

### Resource Monitoring

- CPU monitoring.
- RAM and SWAP monitoring.
- Storage monitoring.
- Network monitoring.
- GPU and VRAM monitoring, when available.
- Temperature monitoring.
- Graphs for tracking system resource usage.
- Internet connection indicator.

### System Information

- Operating system information.
- Motherboard model and manufacturer.
- Processor and memory information.
- X11 or Wayland graphical environment identification.
- Firmware information.
- Disk listing and information.
- Monitor and screen resolution identification.
- Graphical environment and IP address information.
- System uptime.
- Date and time.

### Process Management

- List of running processes and applications.
- Application identification and icons.
- CPU and memory usage monitoring.
- Disk and network usage information.
- Per-process GPU usage monitoring, when available.
- Process management through an interactive window.
- Ability to terminate processes.
- Management of applications configured to launch automatically when the user session starts.

### Steam Integration

**Experimental feature.**

- Mechanisms for identifying Steam games and related processes.
- Integration with the process management module.

### Reports

- PDF system report generation.
- Reports adapted to the language selected in the application.
- Hardware and operating system information included in reports.

### Internationalization

RPanel features an integrated language system with support for 14 languages:

- Brazilian Portuguese
- English
- Spanish
- Japanese
- Mandarin Chinese
- Russian
- German
- French
- Italian
- Thai
- Korean
- Hindi
- Arabic
- Turkish

## Compatibility

RPanel was developed for Linux and tested on different distributions and desktop environments. Most tests were performed in virtual machines.

| Distribution | VM | Result |
|---|---|---|
| Ubuntu 26.04 | No | Tested |
| Kubuntu 26 | Yes | Tested |
| Lubuntu 26 | Yes | Tested |
| Xubuntu 26 | Yes | Tested |
| Ubuntu MATE | Yes | Partial compatibility |
| Linux Mint 22 MATE | Yes | Pending |
| Linux Mint 22 Cinnamon | Yes | Compatible, with interface bugs |
| Zorin OS | Yes | Tested |
| elementary OS | Yes | Tested |
| Pop!_OS | Yes | Tested |
| Debian 13 | Yes | Tested |
| Kali Linux | Yes | Tested |

Compatibility may vary depending on the distribution, desktop environment, session services, and system configuration. Some features also depend on the availability of information provided by the kernel and hardware drivers.

## Technologies Used

- **Rust:** processing, monitoring, and operating system integration.
- **React:** graphical user interface development.
- **Tauri 2:** desktop application framework and integration.
- **JavaScript, HTML, and CSS:** interface development.

## Installation

Visit the [Releases](https://github.com/BrunoBarelaFernandes/RPanel/releases) section to find available RPanel versions.

Download the package compatible with your Linux distribution and install it according to the provided package format.

## Future Vision

RPanel is still under active development. Version 2.0.0 represents a significant step forward in implementing the project's original goals, but further features and improvements are still planned.

Version **3.0.0** aims to expand the application's capabilities even further, enhancing system monitoring, process management, and system analysis.

Future goals include improved performance graphs, expanded hardware and process information, new integration possibilities with the operating system, and further improvements to the overall user experience.

## Developer

**Bruno Barela Fernandes**

- GitHub: [BrunoBarelaFernandes](https://github.com/BrunoBarelaFernandes)
- Project: [RPanel](https://github.com/BrunoBarelaFernandes/RPanel)

## Current Version

**2.0.0**

---

[Português](README.md) | [English](README.en.md)
