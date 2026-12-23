# Read-only AMD telemetry

The optional Linux example reads one PCI device on explicit request. The normal replay command stays offline. This adapter does not start a worker, enable acceleration, write driver settings, or protect a running Osiris installation.

For a supported AMDGPU device, substitute its full PCI address in the form `domain:bus:slot.function` for the variable below. Leave it unset to skip the probe.

```sh
cargo run --offline --locked --example telemetry -- "$GPU_PCI_ADDRESS"
```

- Check runtime power state first. Skip sensor enumeration if the device is asleep, resuming or in an unknown state. Recheck before and after the read. A power-state transition between sysfs operations remains possible.
- Require the AMD vendor ID, amdgpu driver, and one amdgpu hwmon directory pointing back to the selected PCI device. Check directory identities and the model ID again after sampling. A replaced monitor requires a new reader.
- Require unique edge, junction and memory labels with individual critical limits. The [Linux AMDGPU interface](https://docs.kernel.org/gpu/amdgpu/thermal.html) reports millidegrees Celsius. Round readings up and limits down before computing whole-degree headroom. Unsupported devices, including many integrated GPUs, stay blocked.
- Feed the result into the existing supervisor using `AmdReader::update`. The caller supplies monotonic ticks and must check the supervisor mode even after a valid reading. Valid telemetry can still be too hot. A missing, invalid, slow or inactive device blocks admission and cancels owned work.

## Validation and limits

Tests build synthetic sysfs trees. They cover inactive devices, changed identities, invalid addresses, missing limits, malformed numbers, duplicate labels, temperature rounding, suspend and over-temperature cancellation. No hardware is needed for CI.

A one-shot read cannot verify cooling performance. Elapsed read time is checked on return. A blocked kernel read requires an independent watchdog. Repeated identical values can be normal, so they alone cannot distinguish a failed sensor from a steady temperature. Hardware monitoring, resident workers and sleep notifications are not enabled on the desktop.
