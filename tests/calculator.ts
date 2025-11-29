import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Calculator } from "../target/types/calculator";
import { assert } from "chai";

describe("calculator", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.calculator as Program<Calculator>;

  it("Is initialized!", async () => {
    // Add your test here.

    const newAccount = anchor.web3.Keypair.generate();
    const tx = await program.methods.initialize(2).accounts({
      dataAccount : newAccount.publicKey,
      signer : anchor.getProvider().wallet.publicKey
    }).signers([newAccount]).rpc();
    console.log("Your transaction signature", tx);
    const account = await program.account.datashape.fetch(newAccount.publicKey);

    assert(account.num==2);



    
    
  });
});
 