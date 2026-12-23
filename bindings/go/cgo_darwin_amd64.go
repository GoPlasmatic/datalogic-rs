//go:build darwin && amd64

package datalogic

// Security covers a small bit of `getrandom`/std on darwin. libpthread/libm/libdl come from libstd.

// #cgo LDFLAGS: ${SRCDIR}/lib/darwin_amd64/libdatalogic_c.a -framework Security -lm -ldl -lpthread
import "C"
