import React from "react";
import ReactDOM from "react-dom/client";
import { AnchorProvider, BN, Idl, Program } from "@coral-xyz/anchor";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import {
  Connection,
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  VersionedTransaction,
} from "@solana/web3.js";
import "./styles.css";

function App() {
  const [wallet, setWallet] = React.useState<PublicKey | null>(null);
  const [program, setProgram] = React.useState<Program | null>(null);
  const [supply, setSupply] = React.useState("1000");
  const [decimals, setDecimals] = React.useState("6");
  const [status, setStatus] = React.useState("Подключите кошелёк, чтобы создать токен.");
  const [signature, setSignature] = React.useState<string | null>(null);

  async function connectWallet() {
    const phantom = window.solana;
    if (!phantom?.isPhantom) {
      setStatus("Установите Phantom и выберите в нём нужную сеть.");
      return;
    }

    try {
      const result = await phantom.connect();
      const connection = new Connection(
        import.meta.env.VITE_RPC_URL ?? "http://127.0.0.1:8899",
        "confirmed",
      );
      const provider = new AnchorProvider(
        connection,
        {
          publicKey: result.publicKey,
          signTransaction: phantom.signTransaction.bind(phantom),
          signAllTransactions: phantom.signAllTransactions.bind(phantom),
        },
        { commitment: "confirmed" },
      );
      const response = await fetch("/idl/launchpad_minter.json");
      if (!response.ok) {
        throw new Error("Сначала выполните make build, чтобы скопировать IDL");
      }
      const idl = (await response.json()) as Idl;

      setWallet(result.publicKey);
      setProgram(new Program(idl, provider));
      setStatus("Кошелёк подключён. Параметры токена готовы.");
    } catch (error) {
      setStatus(String(error));
    }
  }

  async function createToken(event: React.FormEvent) {
    event.preventDefault();
    if (!program || !wallet) {
      setStatus("Сначала подключите кошелёк.");
      return;
    }

    const tokenSupply = Number(supply);
    const tokenDecimals = Number(decimals);
    if (!Number.isSafeInteger(tokenSupply) || tokenSupply <= 0) {
      setStatus("Supply должен быть положительным целым числом.");
      return;
    }
    if (!Number.isInteger(tokenDecimals) || tokenDecimals < 0 || tokenDecimals > 9) {
      setStatus("Decimals должен быть от 0 до 9.");
      return;
    }

    try {
      setStatus("Создаём Mint и ваш token account…");
      setSignature(null);

      const mint = Keypair.generate();
      const [config] = PublicKey.findProgramAddressSync(
        [new TextEncoder().encode("config")],
        program.programId,
      );
      const [mintAuthority] = PublicKey.findProgramAddressSync(
        [new TextEncoder().encode("mint-authority")],
        program.programId,
      );
      const configAccount = (await (
        program.account as unknown as {
          minterConfig: { fetch(address: PublicKey): Promise<unknown> };
        }
      ).minterConfig.fetch(config)) as {
        treasury: PublicKey;
        oracleState: PublicKey;
      };
      const tokenAccount = getAssociatedTokenAddressSync(mint.publicKey, wallet);
      const transactionSignature = await program.methods
        .createToken(tokenDecimals, new BN(tokenSupply))
        .accountsPartial({
          config,
          oracleState: configAccount.oracleState,
          mintAuthority,
          mint: mint.publicKey,
          userTokenAccount: tokenAccount,
          treasury: configAccount.treasury,
          payer: wallet,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .signers([mint])
        .rpc();

      setSignature(transactionSignature);
      setStatus(`Токен создан: ${mint.publicKey.toBase58()}`);
    } catch (error) {
      setStatus(String(error));
    }
  }

  const explorerCluster = (import.meta.env.VITE_RPC_URL ?? "").includes("devnet")
    ? "?cluster=devnet"
    : "?cluster=custom";

  return (
    <main className="page-shell">
      <section className="intro">
        <p className="eyebrow">Solana · Module 7</p>
        <h1>Mini Launchpad</h1>
        <p className="lead">
          Создайте SPL-токен с фиксированным supply. Комиссия рассчитывается по
          свежей цене SOL из on-chain oracle.
        </p>
        <div className="checks" aria-label="Возможности проекта">
          <span>Oracle PDA</span>
          <span>Safe math</span>
          <span>SPL CPI</span>
        </div>
      </section>

      <section className="card">
        <div className="card-heading">
          <div>
            <p className="step">Новый запуск</p>
            <h2>Параметры токена</h2>
          </div>
          <button className="wallet-button" type="button" onClick={connectWallet}>
            {wallet ? shortAddress(wallet) : "Подключить Phantom"}
          </button>
        </div>

        <form onSubmit={createToken}>
          <label>
            Initial supply
            <input
              inputMode="numeric"
              value={supply}
              onChange={(event) => setSupply(event.target.value)}
            />
          </label>
          <label>
            Decimals
            <input
              inputMode="numeric"
              value={decimals}
              onChange={(event) => setDecimals(event.target.value)}
            />
          </label>
          <button className="submit-button" type="submit" disabled={!wallet}>
            Создать токен
          </button>
        </form>

        <div className="status" aria-live="polite">
          <span className="status-dot" />
          <p>{status}</p>
        </div>
        {signature && (
          <a
            className="transaction-link"
            href={`https://explorer.solana.com/tx/${signature}${explorerCluster}`}
            target="_blank"
            rel="noreferrer"
          >
            Открыть транзакцию в Explorer
          </a>
        )}
      </section>
    </main>
  );
}

function shortAddress(publicKey: PublicKey): string {
  const address = publicKey.toBase58();
  return `${address.slice(0, 4)}…${address.slice(-4)}`;
}

declare global {
  interface Window {
    solana?: {
      isPhantom?: boolean;
      connect(): Promise<{ publicKey: PublicKey }>;
      signTransaction<T extends Transaction | VersionedTransaction>(transaction: T): Promise<T>;
      signAllTransactions<T extends Transaction | VersionedTransaction>(
        transactions: T[],
      ): Promise<T[]>;
    };
  }
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
