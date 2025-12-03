import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { RaydiumLaunchlabCpi } from "../target/types/raydium_launchlab_cpi";
import { Keypair, PublicKey, ComputeBudgetProgram } from "@solana/web3.js";
import { config } from "dotenv";
import bs58 from "bs58";
import BN from "bn.js";

config({ path: "./tests/.env" });

const USER_POOL_COUNT_SEED = "user_pool_count";
const BASE_MINT_SEED = "base_mint";

describe("raydium-launchlab-cpi", () => {
  // Configure the client to use the local cluster (Surfpool).
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace
    .raydiumLaunchlabCpi as Program<RaydiumLaunchlabCpi>;

  const userKeypair = Keypair.fromSecretKey(
    bs58.decode(process.env.USER_PRIVATE_KEY!)
  );
  const user = userKeypair.publicKey;

  const getUserPoolCount = async (userPubkey: PublicKey): Promise<BN> => {
    const userPoolCountAddress = PublicKey.findProgramAddressSync(
      [Buffer.from(USER_POOL_COUNT_SEED), userPubkey.toBuffer()],
      program.programId
    )[0];

    try {
      const userPoolCountAccount = await program.account.userPoolCount.fetch(
        userPoolCountAddress
      );
      return userPoolCountAccount.count;
    } catch (err) {
      // Account doesn't exist, return 0 (for first pool)
      console.log("userPoolCount not found, using count=0");
      return new BN(0);
    }
  };

  const logTxnSignature = (tx: string) => {
    console.log(
      "Your transaction signature",
      `https://explorer.solana.com/tx/${tx}?cluster=${process.env.NETWORK}` // Adjust for Surfpool if needed
    );
  };

  // RPC call helper for Surfpool airdrops (from abt-presale.ts)
  const rpcCall = async (method: string, params: any) => {
    return fetch(program.provider.connection.rpcEndpoint, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        jsonrpc: "2.0",
        id: 1,
        method,
        params,
      }),
    });
  };

  before(async () => {
    const keypairs = [userKeypair];
    const lamports = 100 * 10 ** 9; // 100 SOL

    const promises: Array<Promise<Response>> = [];

    for (const keypair of keypairs) {
      // Airdrop SOL
      const call1 = rpcCall("surfnet_setAccount", [
        keypair.publicKey,
        { lamports },
      ]);

      promises.push(call1);
    }

    await Promise.all(promises).catch((err) => {
      console.log("Error in airdropping accounts", err);
    });
  });

  it("Create Pool", async () => {
    const poolCount = await getUserPoolCount(user); // Now returns 0 if not exists
    console.log("Current pool count for user:", poolCount.toString());
    // Derive base_mint PDA
    const [baseMint] = PublicKey.findProgramAddressSync(
      [
        Buffer.from(BASE_MINT_SEED),
        user.toBuffer(),
        poolCount.toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    console.log("Creating pool with baseMint:", baseMint.toBase58());

    const args = {
      name: "Test Token",
      symbol: "TTK",
      uri: "https://example.com/metadata",
      decimals: 6,
      poolCount,
    };

    const computeUnitIx = ComputeBudgetProgram.setComputeUnitLimit({
      units: 500_000,
    });

    const tx = await program.methods
      .createPool(args)
      .accountsPartial({
        payer: user,
        creator: user,
      })
      .preInstructions([
        computeUnitIx, // Request 500k CUs (adjust if needed)
      ])
      .signers([userKeypair])
      .rpc();

    logTxnSignature(tx);
  });
});
