# Mystify for iPad

This folder contains the native iPadOS application wrapper.

The app uses Winit's iOS entry point. Xcode starts `start_winit_app()` from the Rust static library, and Winit owns the UIKit application lifecycle and display loop.

## Build

The GitHub Actions workflow builds the Rust library for `aarch64-apple-ios`, generates the Xcode project from `project.yml`, and compiles an unsigned `.app` bundle.

The current CI artifact is unsigned and cannot be installed directly on an iPad. Device installation requires an Apple development signing identity and a matching provisioning profile.

The app is configured as an iPad-only, full-screen app and supports portrait and landscape orientations.
