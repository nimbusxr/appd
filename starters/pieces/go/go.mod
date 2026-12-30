module github.com/nimbusxr/appd/starters/pieces/go

go 1.26

// The SDK it was released with. (A release writes it: release-please-config.json names this file.)
require github.com/nimbusxr/appd/sdk/go v0.1.2026123001 // x-release-please-version

// Only here. Whoever uses this module takes the SDK from its tag.
replace github.com/nimbusxr/appd/sdk/go => ../../../sdk/go
