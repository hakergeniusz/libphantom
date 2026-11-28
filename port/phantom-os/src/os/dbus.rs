// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/dbus.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! D-Bus activation detection (Linux).

use super::EnvMap;

/// Returns true if the program was launched by D-Bus activation.
/// D-Bus activation sets DBUS_STARTER_ADDRESS and DBUS_STARTER_BUS_TYPE;
/// presence of both variables is enough, regardless of value.
pub fn launched_by_dbus_activation(environ_map: &EnvMap) -> bool {
    environ_map.contains_key("DBUS_STARTER_ADDRESS")
        && environ_map.contains_key("DBUS_STARTER_BUS_TYPE")
}

/// Seam helper retained from T-0006.
pub fn launched_by_dbus_activation_current() -> bool {
    launched_by_dbus_activation(&super::environ_map())
}
