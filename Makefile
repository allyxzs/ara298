# ARA 298 — Cartas & Correspondências
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara298 demo

serve: build
	./bin/ara298 serve

grafico: build
	./bin/ara298 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara298 grafico /tmp/ara298-grafico-check.svg
	diff assets/grafico.svg /tmp/ara298-grafico-check.svg
	./bin/ara298 demo > /dev/null
	./bin/ara298 analisar exemplo/cartas.json > /dev/null

clean:
	cargo clean
