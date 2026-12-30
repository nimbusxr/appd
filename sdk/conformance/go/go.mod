module conformance

go 1.26

require (
	// (Not below the one that the pieces name.)
	github.com/nimbusxr/appd/sdk/go v0.1.2026122903 // x-release-please-version
	github.com/nimbusxr/appd/starters/pieces/go v0.0.0
)

replace (
	github.com/nimbusxr/appd/sdk/go => ../../go
	github.com/nimbusxr/appd/starters/pieces/go => ../../../starters/pieces/go
)
