import { AnchorProvider, BN, Idl, Program, Wallet } from "@coral-xyz/anchor";
import { Connection, Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import "dotenv/config";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { resolve } from "node:path";

const rpcUrl = process.env.RPC_URL ?? "http://127.0.0.1:8899";
const walletPath = expandHome(
  process.env.ANCHOR_WALLET ?? "~/.config/solana/id.json",
);
const priceCents = new BN(process.env.SOL_PRICE_CENTS ?? "15000");
const feeCents = new BN(process.env.LAUNCH_FEE_CENTS ?? "500");
const maxPriceAge = new BN(process.env.MAX_PRICE_AGE ?? "300");

const payer = readKeypair(walletPath);
const connection = new Connection(rpcUrl, "confirmed");
const provider = new AnchorProvider(connection, new Wallet(payer), {
  commitment: "confirmed",
});

const oracleProgram = loadProgram("launchpad_oracle", provider);
const minterProgram = loadProgram("launchpad_minter", provider);
const [oracleState] = PublicKey.findProgramAddressSync(
  [Buffer.from("oracle")],
  oracleProgram.programId,
);
const [config] = PublicKey.findProgramAddressSync(
  [Buffer.from("config")],
  minterProgram.programId,
);

const oracleAccount = await connection.getAccountInfo(oracleState);
if (oracleAccount === null) {
  const signature = await oracleProgram.methods
    .initialize(priceCents)
    .accountsPartial({
      oracleState,
      authority: payer.publicKey,
      systemProgram: SystemProgram.programId,
    })
    .rpc();
  console.log(`Oracle initialized: ${signature}`);
} else {
  console.log("Oracle is already initialized");
}

const configAccount = await connection.getAccountInfo(config);
if (configAccount === null) {
  const signature = await minterProgram.methods
    .initialize(payer.publicKey, feeCents, maxPriceAge)
    .accountsPartial({
      config,
      oracleState,
      admin: payer.publicKey,
      systemProgram: SystemProgram.programId,
    })
    .rpc();
  console.log(`Minter initialized: ${signature}`);
} else {
  console.log("Minter is already initialized");
}

console.log(`ORACLE_PROGRAM_ID=${oracleProgram.programId.toBase58()}`);
console.log(`MINTER_PROGRAM_ID=${minterProgram.programId.toBase58()}`);
console.log(`ORACLE_STATE_PUBKEY=${oracleState.toBase58()}`);
console.log(`MINTER_CONFIG_PUBKEY=${config.toBase58()}`);

function loadProgram(name: string, anchorProvider: AnchorProvider): Program {
  const idlPath = resolve("target", "idl", `${name}.json`);
  const idl = JSON.parse(readFileSync(idlPath, "utf8")) as Idl;
  return new Program(idl, anchorProvider);
}

function readKeypair(path: string): Keypair {
  const secret = JSON.parse(readFileSync(path, "utf8")) as number[];
  return Keypair.fromSecretKey(Uint8Array.from(secret));
}

function expandHome(path: string): string {
  return path.startsWith("~/") ? resolve(homedir(), path.slice(2)) : path;
}
