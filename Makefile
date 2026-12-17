.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1387 demo
serve: build
	./bin/ara1387 serve
grafico: build
	./bin/ara1387 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1387 grafico grafico-check.svg
	diff assets/grafico.svg grafico-check.svg
	rm -f grafico-check.svg
	./bin/ara1387 demo > /dev/null
	./bin/ara1387 archive exemplo/registros.json > /dev/null
clean:
	cargo clean
