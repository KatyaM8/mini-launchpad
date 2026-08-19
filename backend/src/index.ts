import { AnchorProvider, BN, Idl, Program, Wallet } from "@coral-xyz/anchor";
import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import "dotenv/config";
import express from "express";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const app = express();
const port = Number(process.env.PORT ?? 3001);
const rpcUrl = process.env.RPC_URL ?? "http://127.0.0.1:8899";
const oracleState = new PublicKey(required("ORACLE_STATE_PUBKEY"));
const authority = readKeypair(
  expandHome(process.env.AUTHORITY_KEYPAIR ?? "~/.config/solana/id.json"),
);
const connection = new Connection(rpcUrl, "confirmed");
const provider = new AnchorProvider(connection, new Wallet(authority), {
  commitment: "confirmed",
});
const idlPath = fileURLToPath(
  new URL("../../target/idl/launchpad_oracle.json", import.meta.url),
);
const program = new Program(
  JSON.parse(readFileSync(idlPath, "utf8")) as Idl,
  provider,
);

app.use(express.json());

app.get("/health", (_request, response) => {
  response.json({
    ok: true,
    rpcUrl,
    oracleState: oracleState.toBase58(),
  });
});

app.post("/update", async (request, response) => {
  try {
    const priceCents = Number(
      request.body.priceCents ?? process.env.SOL_PRICE_CENTS,
    );
    if (!Number.isSafeInteger(priceCents) || priceCents <= 0) {
      response.status(400).json({ error: "priceCents must be a positive integer" });
      return;
    }

    const signature = await program.methods
      .updatePrice(new BN(priceCents))
      .accountsPartial({
        oracleState,
        authority: authority.publicKey,
      })
      .rpc();
    response.json({ signature, priceCents });
  } catch (error) {
    response.status(500).json({ error: String(error) });
  }
});

app.listen(port, () => {
  console.log(`Oracle backend: http://127.0.0.1:${port}`);
});

function required(name: string): string {
  const value = process.env[name];
  if (!value) {
    throw new Error(`${name} is required in backend/.env`);
  }
  return value;
}

function readKeypair(path: string): Keypair {
  const secret = JSON.parse(readFileSync(path, "utf8")) as number[];
  return Keypair.fromSecretKey(Uint8Array.from(secret));
}

function expandHome(path: string): string {
  return path.startsWith("~/") ? resolve(homedir(), path.slice(2)) : path;
}
