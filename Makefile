# ARA 465 — Fuso

.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara465 demo

serve: build
	./bin/ara465 serve

grafico: build
	./bin/ara465 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara465 grafico /tmp/grafico-465.svg
	diff assets/grafico.svg /tmp/grafico-465.svg

clean:
	cargo clean
