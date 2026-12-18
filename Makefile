.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2075 demo
serve: build
	./bin/ara2075 serve
grafico: build
	./bin/ara2075 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2075 grafico /tmp/ara2075-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2075-grafico-check.svg
	./bin/ara2075 demo > /dev/null
	./bin/ara2075 build exemplo/cenas.json > /dev/null
	./bin/ara2075 --version
clean:
	cargo clean
