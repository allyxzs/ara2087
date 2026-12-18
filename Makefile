.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2087 demo
serve: build
	./bin/ara2087 serve
grafico: build
	./bin/ara2087 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2087 grafico /tmp/ara2087-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2087-grafico-check.svg
	./bin/ara2087 demo > /dev/null
	./bin/ara2087 scenarios exemplo/cenarios.json > /dev/null
clean:
	cargo clean
