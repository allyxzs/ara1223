.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1223 demo
grafico: build
	./bin/ara1223 grafico assets/grafico.svg
serve: build
	./bin/ara1223 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1223 grafico /tmp/ara1223-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1223-grafico-check.svg
	./bin/ara1223 demo > /dev/null
	./bin/ara1223 assist exemplo/entregas.json > /dev/null
clean:
	cargo clean
