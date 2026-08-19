.PHONY: install validator build deploy init test backend frontend

install:
	npx yarn install
	npm install --prefix backend
	npm install --prefix frontend

validator:
	solana-test-validator --reset

build:
	anchor build
	npx tsx scripts/copy-idls.ts

deploy:
	anchor deploy

init:
	npx tsx scripts/init.ts

deploy-devnet:
	anchor deploy --provider.cluster devnet

init-devnet:
	RPC_URL=https://api.devnet.solana.com npx tsx scripts/init.ts

create-devnet-tokens:
	RPC_URL=https://api.devnet.solana.com npx tsx scripts/create-tokens.ts 3

test: build
	cargo test --manifest-path tests/Cargo.toml -- --nocapture

backend:
	npm run dev --prefix backend

frontend:
	npm run dev --prefix frontend
