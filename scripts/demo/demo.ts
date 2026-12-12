import { AnchorProvider, BN, Program, Wallet } from "@anchor-lang/core";
import {
  Connection,
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  SYSVAR_CLOCK_PUBKEY,
  SystemProgram,
  Transaction,
} from "@solana/web3.js";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  TOKEN_2022_PROGRAM_ID,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";
import { createHash } from "crypto";
import fs from "fs";
import os from "os";
import path from "path";

const RPC = process.env.DEVNET_RPC ?? "https://api.devnet.solana.com";
const ADMIN_PATH =
  process.env.ADMIN_KEYPAIR ??
  path.join(os.homedir(), ".config/solana/verdicred-admin.json");
const IDL_PATH = path.join(__dirname, "../../target/idl/verdicred.json");
const WALLETS_PATH = path.join(__dirname, ".wallets.json");
const OUT_PATH = path.join(__dirname, "../../docs/devnet-demo.md");

const loadKeypair = (p: string) =>
  Keypair.fromSecretKey(
    Uint8Array.from(JSON.parse(fs.readFileSync(p, "utf8"))),
  );

const admin = loadKeypair(ADMIN_PATH);
const conn = new Connection(RPC, "confirmed");
const provider = new AnchorProvider(conn, new Wallet(admin), {
  commitment: "confirmed",
});
const idl = JSON.parse(fs.readFileSync(IDL_PATH, "utf8"));
const program = new Program(idl as any, provider);
const PROGRAM_ID = new PublicKey(idl.address);
const LOADER = new PublicKey("BPFLoaderUpgradeab1e11111111111111111111111");

// Demo wallets are kept between runs, so you fund them once.
function demoWallets() {
  if (fs.existsSync(WALLETS_PATH)) {
    const raw = JSON.parse(fs.readFileSync(WALLETS_PATH, "utf8"));
    return Object.fromEntries(
      Object.entries(raw).map(([k, v]) => [
        k,
        Keypair.fromSecretKey(Uint8Array.from(v as number[])),
      ]),
    ) as Record<"owner" | "attester", Keypair>;
  }
  const w = { owner: Keypair.generate(), attester: Keypair.generate() };
  fs.writeFileSync(
    WALLETS_PATH,
    JSON.stringify({
      owner: Array.from(w.owner.secretKey),
      attester: Array.from(w.attester.secretKey),
    }),
  );
  return w;
}
const { owner, attester } = demoWallets();

// ---- addresses
const u64le = (n: number) => new BN(n).toArrayLike(Buffer, "le", 8);
const u32le = (n: number) => new BN(n).toArrayLike(Buffer, "le", 4);
const pda = (seeds: Buffer[]) =>
  PublicKey.findProgramAddressSync(seeds, PROGRAM_ID)[0];
const configPda = pda([Buffer.from("config")]);
const attesterPda = (w: PublicKey) =>
  pda([Buffer.from("attester"), w.toBuffer()]);
const projectPda = (o: PublicKey, id: number) =>
  pda([Buffer.from("project"), o.toBuffer(), u64le(id)]);
const periodPda = (project: PublicKey, i: number) =>
  pda([Buffer.from("period"), project.toBuffer(), u32le(i)]);
const mintPda = (period: PublicKey) =>
  pda([Buffer.from("credit_mint"), period.toBuffer()]);
const retirementPda = (mint: PublicKey, holder: PublicKey, id: number) =>
  pda([
    Buffer.from("retirement"),
    mint.toBuffer(),
    holder.toBuffer(),
    u64le(id),
  ]);
const programData = PublicKey.findProgramAddressSync(
  [PROGRAM_ID.toBuffer()],
  LOADER,
)[0];
const ata = (mint: PublicKey, w: PublicKey) =>
  getAssociatedTokenAddressSync(mint, w, false, TOKEN_2022_PROGRAM_ID);

// ---- logging
const lines: string[] = [];
const link = (sig: string) =>
  `https://explorer.solana.com/tx/${sig}?cluster=devnet`;
function note(text: string) {
  console.log(text);
  lines.push(text);
}
async function step(title: string, run: () => Promise<string>) {
  const sig = await run();
  note(`- ${title}: ${link(sig)}`);
}

async function fund(to: PublicKey) {
  if ((await conn.getBalance(to)) >= 0.15 * LAMPORTS_PER_SOL) return;
  const tx = new Transaction().add(
    SystemProgram.transfer({
      fromPubkey: admin.publicKey,
      toPubkey: to,
      lamports: 0.25 * LAMPORTS_PER_SOL,
    }),
  );
  await provider.sendAndConfirm(tx);
}

async function main() {
  note(`# VerdiCred Devnet demo\n`);
  note(`Program: ${PROGRAM_ID.toBase58()}`);
  note(`Admin: ${admin.publicKey.toBase58()}`);
  note(`Owner: ${owner.publicKey.toBase58()}`);
  note(`Attester: ${attester.publicKey.toBase58()}\n`);

  await fund(owner.publicKey);
  await fund(attester.publicKey);

  // IX-01, only the first time
  if (!(await conn.getAccountInfo(configPda))) {
    await step("IX-01 initialize_registry (Admin = upgrade authority)", () =>
      program.methods
        .initializeRegistry()
        .accountsPartial({
          admin: admin.publicKey,
          config: configPda,
          program: PROGRAM_ID,
          programData,
          systemProgram: SystemProgram.programId,
        })
        .rpc(),
    );
  } else {
    note(`- IX-01 initialize_registry: already done on an earlier run`);
  }

  // IX-02, only the first time
  if (!(await conn.getAccountInfo(attesterPda(attester.publicKey)))) {
    await step("IX-02 authorize_attester", () =>
      program.methods
        .authorizeAttester(attester.publicKey)
        .accountsPartial({
          admin: admin.publicKey,
          config: configPda,
          attester: attesterPda(attester.publicKey),
          systemProgram: SystemProgram.programId,
        })
        .rpc(),
    );
  } else {
    note(`- IX-02 authorize_attester: already done on an earlier run`);
  }

  // A new project on every run
  const projectId = Date.now();
  const project = projectPda(owner.publicKey, projectId);
  const methodology = 7;

  await step("IX-04 register_project", () =>
    program.methods
      .registerProject(new BN(projectId), methodology)
      .accountsPartial({
        owner: owner.publicKey,
        project,
        systemProgram: SystemProgram.programId,
      })
      .signers([owner])
      .rpc(),
  );

  await step("IX-10 assign_attester (Admin)", () =>
    program.methods
      .assignAttester()
      .accountsPartial({
        admin: admin.publicKey,
        config: configPda,
        project,
        attester: attesterPda(attester.publicKey),
        currentAttester: null,
      })
      .rpc(),
  );

  const now = Math.floor(Date.now() / 1000);
  const period = periodPda(project, 0);
  await step("IX-05 register_period (ended 5 minutes ago)", () =>
    program.methods
      .registerPeriod(new BN(now - 100 * 86400), new BN(now - 300))
      .accountsPartial({
        owner: owner.publicKey,
        project,
        period,
        systemProgram: SystemProgram.programId,
      })
      .signers([owner])
      .rpc(),
  );

  const hash = createHash("sha256")
    .update(`demo evidence bundle ${projectId}`)
    .digest();
  const cid = `bafy-demo-${projectId}`;
  const quantity = 500;
  await step("IX-06 commit_evidence (hash + CID + quantity)", () =>
    program.methods
      .commitEvidence(Array.from(hash), cid, new BN(quantity))
      .accountsPartial({
        owner: owner.publicKey,
        project,
        period,
        previousAttester: null,
      })
      .signers([owner])
      .rpc(),
  );

  // The refusal for the demo: issuing before any attestation
  const mint = mintPda(period);
  const ownerAta = ata(mint, owner.publicKey);
  try {
    await program.methods
      .issueCredits()
      .accountsPartial({
        owner: owner.publicKey,
        config: configPda,
        project,
        period,
        attester: null,
        creditMint: mint,
        ownerCreditAta: ownerAta,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([owner])
      .rpc();
    throw new Error("UNEXPECTED SUCCESS");
  } catch (e: any) {
    if (e?.message === "UNEXPECTED SUCCESS") throw e;
    const why = String(e?.error?.errorCode?.code ?? e?.message ?? e).slice(
      0,
      160,
    );
    note(`- REFUSED as expected: issue before attestation -> ${why}`);
  }

  await step("IX-07 attest_period (signed by the assigned Attester)", () =>
    program.methods
      .attestPeriod(Array.from(hash), new BN(quantity), methodology)
      .accountsPartial({
        attesterWallet: attester.publicKey,
        attester: attesterPda(attester.publicKey),
        project,
        period,
        previousAttester: null,
      })
      .signers([attester])
      .rpc(),
  );

  await step("IX-08 issue_credits (mint, then mint authority removed)", () =>
    program.methods
      .issueCredits()
      .accountsPartial({
        owner: owner.publicKey,
        config: configPda,
        project,
        period,
        attester: attesterPda(attester.publicKey),
        creditMint: mint,
        ownerCreditAta: ownerAta,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([owner])
      .rpc(),
  );

  const retireId = 1;
  const retireAmount = 120;
  await step(`IX-09 retire_credits (${retireAmount} burned)`, () =>
    program.methods
      .retireCredits(new BN(retireAmount), new BN(retireId))
      .accountsPartial({
        holder: owner.publicKey,
        period,
        creditMint: mint,
        holderCreditAta: ownerAta,
        retirement: retirementPda(mint, owner.publicKey, retireId),
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        clock: SYSVAR_CLOCK_PUBKEY,
      })
      .signers([owner])
      .rpc(),
  );

  const balance = await conn.getTokenAccountBalance(ownerAta);
  const supply = await conn.getTokenSupply(mint);
  const rec: any = await (program.account as any).retirement.fetch(
    retirementPda(mint, owner.publicKey, retireId),
  );
  const per: any = await (program.account as any).monitoringPeriod.fetch(
    period,
  );
  note(`\n## Final state`);
  note(`- Credit mint: ${mint.toBase58()}`);
  note(
    `- Owner balance: ${balance.value.amount} (expected ${quantity - retireAmount})`,
  );
  note(
    `- Total supply: ${supply.value.amount} (expected ${quantity - retireAmount})`,
  );
  note(
    `- Retirement record: holder ${rec.holder.toBase58()}, amount ${rec.amount.toString()}`,
  );
  note(`- Period status after issuance: ${JSON.stringify(per.status)}`);

  fs.mkdirSync(path.dirname(OUT_PATH), { recursive: true });
  fs.writeFileSync(OUT_PATH, lines.join("\n") + "\n");
  console.log(`\nWritten to ${OUT_PATH}`);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
