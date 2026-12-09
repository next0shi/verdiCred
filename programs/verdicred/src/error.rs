use anchor_lang::prelude::*;

#[error_code]
pub enum VerdiError {
    // IX-01
    NotUpgradeAuthority,
    AlreadyInitialized,
    // IX-02, IX-03, IX-10
    NotAdmin,
    AttesterAlreadyRegistered,
    AttesterNotAuthorized,
    AttesterIsProjectOwner,
    AssignedAttesterStillAuthorized,
    // IX-04, IX-05
    ProjectAlreadyExists,
    NotProjectOwner,
    InvalidPeriodRange,
    PeriodStartsBeforeLatestEnd,
    // IX-06
    PeriodNotEnded,
    ZeroQuantity,
    EmptyCid,
    CidTooLong,
    PeriodAlreadyAttested,
    PeriodAlreadyIssued,
    // IX-07
    NotAuthorizedAttester,
    NotAssignedAttester,
    NoAssignedAttester,
    NoEvidenceCommitted,
    EvidenceHashMismatch,
    QuantityMismatch,
    MethodologyMismatch,
    AlreadyAttested,
    // IX-08
    PeriodNotAttested,
    AttesterNoLongerAuthorized,
    // IX-09
    NotTokenOwner,
    InsufficientBalance,
    ZeroAmount,
    NotVerdiCredMint,

    // Stubs only. Remove when every instruction is implemented.
    NotImplemented,
}
