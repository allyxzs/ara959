# ARA 959 — Cirurgia Robótica
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara959 demo

grafico: build
	./bin/ara959 grafico assets/grafico.svg

serve: build
	./bin/ara959 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara959 grafico /tmp/grafico-959.svg
	diff assets/grafico.svg /tmp/grafico-959.svg
	./bin/ara959 simular exemplo/cenario.json > /dev/null

clean:
	cargo clean
