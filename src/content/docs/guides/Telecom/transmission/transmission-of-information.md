---
title: Information transmission chains and physical processes
---


## Information transmission chains

![Transmission chain](figures/1-transmission-chain.svg)


## The "yogurt pot" telephone

![Yogurt pot telephone](figures/2-yogurt-pot-phone.svg)

## The VoIP telephone

**Voice over Internet Protocol (VoIP)** carries voice over a network that uses the IP protocol (the internet, for example).

The sound of the voice is digitised by the modem/router, which sends it over the internet. If the recipient has no modem, the data is converted to an analogue signal near their home (in a "switch") and carried over the last few metres by the classic public telephone network (PSTN).

![VoIP](figures/3-voip.svg)

## "Classic" telephony

![Classic telephony](figures/4-classic-telephony.svg)

## Criteria for judging transmission quality

### Bit rate

The bit rate describes how fast a signal is transmitted over the channel. It is the number of bits (0s or 1s) that can be sent per unit of time:

$$D = \frac{N}{\Delta t}$$

where *D* is in bit/s, *N* in bits and *Δt* in seconds.

It is also called "bandwidth". This term, borrowed from electronics, is improper, since it normally means the range of frequencies a system reproduces optimally. "Bit rate" is also used.

### Attenuation of a signal

A signal loses power as it travels along a channel. The attenuation *A* of a channel is:

$$A = 10 \log\left(\frac{P_e}{P_r}\right)$$

- *A* is in decibels (dB).
- *Pe* is the power supplied by the transmitter (W).
- *Pr* is the power received by the receiver (W).

The **linear attenuation coefficient** α, in dB/m, is:

$$\alpha = \frac{A}{L}$$

where *L* is the length of the channel in metres.

## Transmission media

### 1. Twisted-pair cables

![Twisted-pair cable](figures/5-twisted-pair.svg)

These cables have at least two copper strands twisted together and covered with insulation. They are used in computer networks, with RJ45 plugs at the ends.

The bit rate depends on the cable's "category". Category 1, now abandoned, could not carry digital data (rate far below 1 Mbit/s). Category 5 is mainly used today: 100 Mbit/s, with an attenuation of about 22 dB per 100 m at 100 MHz.

### 2. Coaxial cables

![Coaxial cable](figures/6-coaxial-cable.svg)

A copper wire surrounded in turn by insulation, a metal shield and an outer sheath. It is mainly used for digital or analogue television (it is the cable to the aerial). It offers 10 Mbit/s with an attenuation of 11.5 dB per 100 m at 100 MHz. It is tending to be abandoned for digital transmission.

### 3. Optical fibres

![Structure of an optical fibre](figures/7-fibre-structure.svg)

Optical fibre is the most valued medium today. It carries data as light pulses, at a far higher rate than other wired media. It consists of a core, a cladding and a protective coating.

It relies on **total internal reflection**: light is "trapped" in the core and travels by reflecting inside it.

![Total internal reflection](figures/8-total-internal-reflection.svg)

- **Multimode** fibres were the first on the market. Their fairly large core can carry several signals (modes) at once. They are often used in local networks.
- **Single-mode** fibre has a very thin core and carries only one signal, but much further. It is used in long-distance networks.

| Type of fibre | Multimode (graded index) | Single-mode |
|---|---|---|
| Linear attenuation at 100 MHz (dB/km) | 1 | 0.5 |
| Bit rate | 300 Mbit/s | 2 Gbit/s |
| Cost | Fairly low | High |

*Source of attenuation values: cvardon.fr*

### 4. Radio links

The medium is an electromagnetic wave with a wavelength between 10⁻³ m and 10⁴ m.

![Radio spectrum](figures/9-radio-spectrum.svg)

Attenuation depends on the material crossed:

| Material | Concrete | Metal | Plaster | Wood | Glass | Brick |
|---|---|---|---|---|---|---|
| Attenuation | High | High | Medium | Low | Low | Low |

The bit rate depends on the technology used to emit the wave:

- **Wi-Fi:** 11 Mbit/s over 100 m.
- **Bluetooth:** 1 Mbit/s over 10 m, with low energy use.
- **Mobile telephony:** GSM 9.6 kbit/s without too much attenuation thanks to relay stations; 3G 100 kbit/s; 4G 100 Mbit/s.
