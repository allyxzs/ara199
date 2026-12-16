.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test --quiet

demo:
	./bin/ara199 demo

grafico:
	./bin/ara199 grafico assets/grafico.svg

serve:
	./bin/ara199 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara199 grafico /tmp/ara199-grafico-check.svg
	diff assets/grafico.svg /tmp/ara199-grafico-check.svg
	./bin/ara199 demo > /dev/null
	./bin/ara199 catalogo exemplo/busca.json > /dev/null

clean:
	rm -rf target bin/.ara199-bin
