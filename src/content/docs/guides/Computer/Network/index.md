---
title: Computer Networks
---

- [Videos in french](https://www.youtube.com/@guillaumeurvoy-keller3951/videos)
- [Computer Networking: A Top-Down Approach](https://gaia.cs.umass.edu/kurose_ross/online_lectures.htm)

## Access to the medium

Access to the medium defines the mechanisms that allow multiple devices to share and coordinate the use of a communication link.

### Deterministic Access Methods

- FDMA (**Frequency Division Multiple Access**): Each user is assigned a distinct frequency band for communication.
- TDMA (**Time Division Multiple Access**): Users share the same frequency band but transmit in different time slots.
- CDMA (**Code Division Multiple Access**): Each user is assigned a unique code, allowing multiple users to transmit simultaneously over the same frequency band.
- OFDMA (**Orthogonal Frequency Division Multiple Access**): A variation of FDMA in which the subcarrier frequencies are selected to be orthogonal in the Fourier domain, improving spectral efficiency and reducing interference.

### Random Multiple Access Methods

- **ALOHA**: When a collision occurs, the transmitter waits for a randomly chosen delay before retransmitting.

- **Slotted ALOHA**: An enhanced version of ALOHA where time is divided into slots, with `T_slot ≥ T_propagation`, reducing the probability of collisions.

- **CSMA (Carrier Sense Multiple Access)**: Stations listen to the channel and transmit only if it is free. If a collision occurs, the signal is corrupted for all stations, and the transmitter waits for a random delay before retrying.

- **CSMA/CD (Carrier Sense Multiple Access with Collision Detection)**: Transmission and collision detection occur simultaneously. The retransmission delay follows a **Binary Exponential Backoff (BEB)** algorithm, where the contention window starts at size 2 and doubles after each collision.

- **CSMA/CA (Carrier Sense Multiple Access with Collision Avoidance)**: An extension of CSMA/CD in which the station continues to sense the channel during the BEB delay to reduce the likelihood of collisions.


# Communication Networks: The Basics

## 1. Point-to-point

Two **nodes** joined by one link.

![Point-to-point link](1-point-to-point.svg)

To connect more than two devices directly, every pair needs its own link: **n(n−1)/2 links** for n nodes. With 6 nodes, that is 15 links.

![Full mesh of 6 nodes](2-full-mesh.svg)

## 2. The scaling problem

Point-to-point **does not scale**. With 100 stations:

- there are 100 × 99 / 2 = **4,950 links**
- each station has to manage **99 links**

The solution is to **group and share** the means of communication, using:

- equipment that can store and direct (route) information
- point-to-point or multipoint links

## 3. Communication network

Terminal devices connect to the network, and any two connected devices can communicate.

![Terminals connected to a network](3-communication-network.svg)

## 4. Switched network

A **switch** (*commutateur*) is a device that forwards information onto the correct link.

![Switched network](4-switched-network.svg)

- **Choosing the link:** the switch reads a destination address (or circuit identifier) and looks it up in a forwarding table.
- **Terminal vs. service communications:** they use the same links, but service (control) traffic serves to run the network, for example to build routing tables, while terminal traffic carries user data.

## 5. Shared channel

All devices are attached to the **same link**, which lets each of them connect (example: a radio link).

![Shared channel](5-shared-channel.svg)

- **Sharing the link:** a medium access control method, such as dividing time or frequency (TDMA, FDMA) or contention (CSMA).
- **Confirming arrival:** the receiver sends an acknowledgement (ACK), and the sender retransmits if none arrives in time.

## Key comparison

| Approach | Principle | Main issue |
|---|---|---|
| Point-to-point | One link per pair | Number of links grows quadratically |
| Switched network | Switches forward data | Choosing the correct link |
| Shared channel | One common link | Sharing access and confirming delivery |

