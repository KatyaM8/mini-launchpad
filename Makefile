.PHONY: install validator build deploy init test backend frontend

install:
	npx yarn install
	npm install --prefix backend
	npm install --prefix frontend

validator:
	solana-test-validator --reset

build:
	anchor build

deploy:
	anchor deploy

init:
	npx tsx scripts/init.ts

test: build
	cargo test --manifest-path tests/Cargo.toml -- --nocapture

backend:
	npm run dev --prefix backend

frontend:
	npm run dev --prefix frontend
