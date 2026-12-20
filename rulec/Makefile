BIN    := rulec
PREFIX ?= $(HOME)/.local
BINDIR := $(PREFIX)/bin
CARGO  ?= cargo

.PHONY: all build release test check clean install uninstall

all: build

build:
	$(CARGO) build

release:
	$(CARGO) build --release

test:
	$(CARGO) test

check:
	$(CARGO) check

clean:
	$(CARGO) clean

install: release
	install -d $(BINDIR)
	install -m 755 target/release/$(BIN) $(BINDIR)/$(BIN)

uninstall:
	rm -f $(BINDIR)/$(BIN)
