# Makes a file as own.capnp is, of the certificates in one or more files (PEM): awk -f make.awk authority.pem > <folder>/own.capnp
BEGIN { printf "const authorities :List(Text) = [" }
/-BEGIN CERTIFICATE-/ { text = ""; inside = 1 }
inside { sub(/\r$/, ""); text = text $0 "\\n" }
/-END CERTIFICATE-/ { if (inside) printf "%s\"%s\"", many++ ? ", " : "", text; inside = 0 }
END { print "];"; if (!many) exit 1 }
