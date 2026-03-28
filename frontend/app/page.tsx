"use client";
import { useConnection, useWallet } from "@solana/wallet-adapter-react";
import { WalletMultiButton } from "@solana/wallet-adapter-react-ui";
import { Program, AnchorProvider, web3, BN, setProvider } from "@coral-xyz/anchor";
import { useState } from "react";
import idl from "./idl/conviction_market.json";

const PROGRAM_ID = new web3.PublicKey("BPkCAwTEsg3GQ44RATkiZLWx5GT7kqsw2zuBiY4UuWcr");

export default function Home() {
  const { connection } = useConnection();
  const wallet = useWallet();
  const [question, setQuestion]   = useState("");
  const [probability, setProb]    = useState(50);
  const [conviction, setConv]     = useState(5);
  const [stake, setStake]         = useState(0.01);
  const [marketKey, setMarketKey] = useState("");
  const [aggregate, setAggregate] = useState<number | null>(null);
  const [status, setStatus]       = useState("");

  function getProgram() {
    const provider = new AnchorProvider(connection, wallet as any, {});
    setProvider(provider);
    return new Program(idl as any, provider);
  }

  async function createMarket() {
    if (!wallet.publicKey) return;
    setStatus("Creating market...");
    try {
      const program = getProgram();
      const resolutionTime = Math.floor(Date.now() / 1000) + 60 * 60 * 24 * 3;
      const [marketPDA] = web3.PublicKey.findProgramAddressSync(
        [Buffer.from("market"), wallet.publicKey.toBuffer(), Buffer.from(question.slice(0, 32))],
        PROGRAM_ID
      );
      const [escrowPDA] = web3.PublicKey.findProgramAddressSync(
        [Buffer.from("escrow"), marketPDA.toBuffer()],
        PROGRAM_ID
      );
      await program.methods
        .createMarket(question, new BN(resolutionTime))
        .accounts({ market: marketPDA, escrow: escrowPDA, creator: wallet.publicKey, systemProgram: web3.SystemProgram.programId })
        .rpc();
      setMarketKey(marketPDA.toString());
      setStatus(`✅ Market created: ${marketPDA.toString()}`);
    } catch (e: any) { setStatus(`❌ ${e.message}`); }
  }

  async function submitPosition() {
    if (!wallet.publicKey || !marketKey) return;
    setStatus("Submitting position...");
    try {
      const program  = getProgram();
      const marketPK = new web3.PublicKey(marketKey);
      const [positionPDA] = web3.PublicKey.findProgramAddressSync(
        [Buffer.from("position"), marketPK.toBuffer(), wallet.publicKey.toBuffer()],
        PROGRAM_ID
      );
      const [escrowPDA] = web3.PublicKey.findProgramAddressSync(
        [Buffer.from("escrow"), marketPK.toBuffer()],
        PROGRAM_ID
      );
      await program.methods
        .submitPosition(probability, conviction, new BN(Math.floor(stake * web3.LAMPORTS_PER_SOL)))
        .accounts({ market: marketPK, position: positionPDA, escrow: escrowPDA, user: wallet.publicKey, systemProgram: web3.SystemProgram.programId })
        .rpc();
      setStatus("✅ Position submitted!");
      const market = await (program.account as any).market.fetch(marketPK);
      setAggregate(market.aggregateProb);
    } catch (e: any) { setStatus(`❌ ${e.message}`); }
  }

  const s: Record<string, React.CSSProperties> = {
    main:    { maxWidth: 580, margin: "40px auto", padding: "0 20px" },
    card:    { background: "#fff", borderRadius: 12, padding: 24, marginBottom: 20, border: "1px solid #eee" },
    input:   { width: "100%", padding: 10, borderRadius: 8, border: "1px solid #ddd", marginBottom: 12, boxSizing: "border-box" as const, fontSize: 14 },
    btn:     { border: "none", borderRadius: 8, padding: "10px 20px", cursor: "pointer", fontSize: 14, color: "#fff" },
    label:   { display: "block", fontSize: 13, color: "#555", marginBottom: 4 },
  };

  return (
    <main style={s.main}>
      <h1 style={{ fontSize: 26, fontWeight: 700, marginBottom: 4 }}>⚡ Conviction Market</h1>
      <p style={{ color: "#777", marginBottom: 24 }}>Stake your belief, not just your bet.</p>

      <div style={{ marginBottom: 24 }}><WalletMultiButton /></div>

      <div style={s.card}>
        <h2 style={{ fontSize: 16, fontWeight: 600, marginBottom: 16 }}>Create a Market</h2>
        <label style={s.label}>Question</label>
        <input style={s.input} value={question} onChange={e => setQuestion(e.target.value)}
          placeholder="Will SOL close above $150 by Friday?" />
        <button style={{ ...s.btn, background: "#512da8" }}
          onClick={createMarket} disabled={!wallet.connected || !question}>
          Create Market
        </button>
      </div>

      <div style={s.card}>
        <h2 style={{ fontSize: 16, fontWeight: 600, marginBottom: 16 }}>Submit Your Position</h2>
        <label style={s.label}>Market Address</label>
        <input style={s.input} value={marketKey} onChange={e => setMarketKey(e.target.value)}
          placeholder="Paste market public key" />
        <label style={s.label}>Probability: <strong>{probability}%</strong></label>
        <input type="range" min={1} max={99} value={probability}
          onChange={e => setProb(+e.target.value)} style={{ width: "100%", marginBottom: 16 }} />
        <label style={s.label}>Conviction: <strong>{conviction} / 10</strong></label>
        <input type="range" min={1} max={10} value={conviction}
          onChange={e => setConv(+e.target.value)} style={{ width: "100%", marginBottom: 16 }} />
        <label style={s.label}>Stake: <strong>{stake} SOL</strong></label>
        <input type="range" min={0.01} max={0.5} step={0.01} value={stake}
          onChange={e => setStake(+e.target.value)} style={{ width: "100%", marginBottom: 16 }} />
        <button style={{ ...s.btn, background: "#1976d2" }}
          onClick={submitPosition} disabled={!wallet.connected || !marketKey}>
          Submit Position
        </button>
      </div>

      {aggregate !== null && (
        <div style={{ ...s.card, textAlign: "center", background: "#f0fdf4" }}>
          <p style={{ color: "#555", marginBottom: 8 }}>Conviction-Weighted Probability</p>
          <div style={{ fontSize: 72, fontWeight: 700, color: "#16a34a" }}>{aggregate}%</div>
          <p style={{ color: "#888", fontSize: 13 }}>stake × conviction × accuracy</p>
        </div>
      )}

      {status && (
        <div style={{ background: "#fffbeb", border: "1px solid #fcd34d", borderRadius: 8, padding: 12, fontSize: 13, wordBreak: "break-all" }}>
          {status}
        </div>
      )}
    </main>
  );
}
