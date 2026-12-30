//! Implementation of the AutoNAT protocol for NAT and firewall detection.
//!
//! # Deprecation
//!
//! `libp2p-autonat` is deprecated and will be removed in a future release. Both the v1 and v2
//! behaviours are affected, and the `autonat` re-export will be dropped from the `libp2p`
//! meta-crate at the next breaking release. See
//! [issue 6860](https://github.com/libp2p/rust-libp2p/issues/6860) for the rationale.
//!
//! ## Detecting a NAT with STUN instead
//!
//! For IPv4, a single STUN binding request tells a node whether it sits behind a NAT without any
//! libp2p connection, Noise handshake or server behaviour in the swarm. Send a binding request to
//! a public STUN server and compare the `XOR-MAPPED-ADDRESS` it returns against the socket's local
//! address. If they differ, the node is behind a NAT.
//!
//! ```no_run
//! use std::net::{SocketAddr, UdpSocket};
//!
//! # fn stun_binding_request(_: &UdpSocket, _: SocketAddr) -> std::io::Result<SocketAddr> {
//! #     unimplemented!("use a STUN client crate to send the binding request")
//! # }
//! # fn example() -> std::io::Result<()> {
//! let socket = UdpSocket::bind("0.0.0.0:0")?;
//! let stun_server: SocketAddr = "stun.l.google.com:19302".parse().unwrap();
//!
//! // Send a STUN binding request and read the reflexive address from its
//! // `XOR-MAPPED-ADDRESS` attribute (use a STUN client crate for the wire format).
//! let reflexive_addr = stun_binding_request(&socket, stun_server)?;
//!
//! let behind_nat = reflexive_addr.ip() != socket.local_addr()?.ip();
//! # let _ = behind_nat;
//! # Ok(())
//! # }
//! ```

#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "v1")]
pub mod v1;

#[cfg(feature = "v2")]
pub mod v2;

#[cfg(feature = "v1")]
#[allow(deprecated)]
pub use v1::*;
