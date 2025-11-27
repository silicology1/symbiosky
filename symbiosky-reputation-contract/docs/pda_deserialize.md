

```rust
use solana_program::borsh::try_from_slice_unchecked;
use symbiosky_contract::state::reputation_voting_state::Scores;

let (scores_pda, _scores_bump) = Pubkey::find_program_address(
    &[
        b"scores",
        author.pubkey().as_ref(),
        proposal_id.to_le_bytes().as_ref(),
    ],
    &PROGRAM_ID,
);
let scores_acc = svm.get_account(&scores_pda).unwrap();
    assert!(
        !scores_acc.data.is_empty(),
        "Scores account missing after bulk votes"
    );

// Deserialize Scores
let score_data = &scores_acc.data[8..];
let score = try_from_slice_unchecked::<Scores>(score_data).unwrap();

println!("scores: {:?}", score.counts);
```
