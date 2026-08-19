import { AnchorProvider, BN, Idl, Program, Wallet } from "@coral-xyz/anchor";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Connection, Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import "dotenv/config";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { resolve } from "node:path";

const rpcUrl = process.env.RPC_URL ?? "http://127.0.0.1:8899";
const walletPath = expandHome(
  process.env.ANCHOR_WALLET ?? "~/.config/solana/id.json",
);
const count = Number(process.argv[2] ?? 1);

if (!Number.isInteger(count) || count < 1 || count > 5) {
  throw new Error("Token count must be an integer from 1 to 5");
}

const payer = readKeypair(walletPath);
const connection = new Connection(rpcUrl, "confirmed");
const provider = new AnchorProvider(connection, new Wallet(payer), {
  commitment: "confirmed",
});
const idl = JSON.parse(
  readFileSync(resolve("target", "idl", "launchpad_minter.json"), "utf8"),
) as Idl;
const program = new Program(idl, provider);

const [config] = PublicKey.findProgramAddressSync(
  [Buffer.from("config")],
  program.programId,
);
const [mintAuthority] = PublicKey.findProgramAddressSync(
  [Buffer.from("mint-authority")],
  program.programId,
);

const configAccount = (await program.account["minterConfig"].fetch(config)) as {
  treasury: PublicKey;
  oracleState: PublicKey;
};

for (let index = 0; index < count; index += 1) {
  const mint = Keypair.generate();
  const tokenAccount = getAssociatedTokenAddressSync(
    mint.publicKey,
    payer.publicKey,
  );
  const signature = await program.methods
    .createToken(6, new BN(1_000 + index * 100))
    .accountsPartial({
      config,
      oracleState: configAccount.oracleState,
      mintAuthority,
      mint: mint.publicKey,
      userTokenAccount: tokenAccount,
      treasury: configAccount.treasury,
      payer: payer.publicKey,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      systemProgram: SystemProgram.programId,
    })
    .signers([mint])
    .rpc();

  const cluster = rpcUrl.includes("devnet") ? "?cluster=devnet" : "?cluster=custom";
  console.log(`Mint ${index + 1}: ${mint.publicKey.toBase58()}`);
  console.log(`Transaction: https://explorer.solana.com/tx/${signature}${cluster}`);
}

function readKeypair(path: string): Keypair {
  const secret = JSON.parse(readFileSync(path, "utf8")) as number[];
  return Keypair.fromSecretKey(Uint8Array.from(secret));
}

function expandHome(path: string): string {
  return path.startsWith("~/") ? resolve(homedir(), path.slice(2)) : path;
}
