# Beta:

- [x] Pairing file placement
- [x] Certificates Screen
- [x] "Accept trust prompts" screen
- [x] App-wide error suggestions
- [x] Ctrl + l logs shortcut
- [x] Pairing file delete
- [x] Language select/settings in guided mode

# Release

- [x] Bypass unsupported browser/OS warning
- [ ] Detect "device is locked" error when pairing (and maybe missing PairRecordData)
- [ ] Detect stupid simple errors (not enough app ids, max installed apps, etc) and show a more clear screen for it
- [x] Anisette Picker
- [x] Auto revoke screen for max certificates
- [ ] Developer Portal Tools (App Ids, Devices, Provisioning Profiles)
- [ ] Pick a license
- [ ] Pairing file versioning
- [ ] Save apple id credentials in the desktop app
- [x] SMS 2FA
- [x] Pairing file management (placing into other apps)
- [ ] Export pairing files
- [ ] Auto anisette fallback (or maybe local anisette???)
- [ ] Add app id saving options
- [ ] Import/Export certs
- [ ] Export accounts?
- [ ] Developer mode detection
- [x] Wireless pairing
- [ ] Reset wireless pairing button
- [ ] No internet warning
- [ ] Options for negative app ids remaining
- [ ] Team chooser
- [ ] Migrate translations to locize
- [x] Export Signed IPAs
- [x] Sign out
- [ ] Minimize full screen errors by default for device scanning errors

# Bugs

- [ ] Download progress broken on desktop
- [x] out of range integral type conversion
- [x] no valid provisioning profile?
- [x] Normalize app id names (remove spaces, special characters, etc) so that more apps work
- [ ] Fix the same device showing up over network and usb breaking things
- [x] Different languages don't change interface size accordingly in some areas
- [ ] Cancelling when selecting ipa doesn't return to select menu on web
- [ ] closing file picker when exporting ipa causes hanging
- [x] signing apps doesn't actually... work on web anymore (oopsies)
- [ ] Investigate why "Enter the correct password for this apple account" error seems to show up randomly
- [ ] Add DeviceNotSupportedByThinning to list of known errors
- [ ] Bitwarden login screen interference
- [ ] Failing to retrieve trusted phone numbers shouldn't be a fatal error
