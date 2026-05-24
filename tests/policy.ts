import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { OculusPolicy } from "../target/types/oculus_policy";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";

describe("oculus-policy", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.OculusPolicy as Program<OculusPolicy>;
  const owner = provider.wallet;
  const agent = Keypair.generate();

  const findPolicy = (a: PublicKey) =>
    PublicKey.findProgramAddressSync(
      [Buffer.from("policy"), a.toBytes()],
      program.programId,
    )[0];

  it("initializes a policy", async () => {
    const policy = findPolicy(agent.publicKey);
    await program.methods
      .initPolicy(agent.publicKey, new anchor.BN(500_000_000), 86_400)
      .accounts({
        policy,
        owner: owner.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const acc = await program.account.policy.fetch(policy);
    expect(acc.dailyLimitUsdc.toString()).to.equal("500000000");
    expect(acc.paused).to.equal(false);
  });

  it("rejects a spend over the limit", async () => {
    const policy = findPolicy(agent.publicKey);
    try {
      await program.methods
        .checkSpend(new anchor.BN(600_000_000), new Array(32).fill(0))
        .accounts({ policy, agent: agent.publicKey })
        .signers([agent])
        .rpc();
      expect.fail("should have thrown");
    } catch (e: any) {
      expect(e.error.errorCode.code).to.equal("LimitExceeded");
    }
  });
});
