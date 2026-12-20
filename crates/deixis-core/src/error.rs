use std::collections::BTreeMap;
use thiserror::Error;

/// Closed set of error codes defined in section 22.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ErrorCode {
    // usage, exit 2
    EUnspecifiedUsage,
    EOutputExists,

    // metadata, exit 3
    EMetadataMissing,
    EMetadataInvalid,
    EMetadataFieldsMissing,
    EAxisUnknown,
    EAxisDomain,
    EAxisCoords,
    EAxisSize,
    EAxisNoRole,
    EUnitMissing,
    EUnitMismatch,
    EOperatorNotApplicable,

    // dataset and io, exit 4
    EDatasetNotFound,
    EDatasetUnreadable,
    EDatasetHashMismatch,
    EDatasetUnparsable,
    EDatasetUnsupportedSubset,
    EDatasetKindMismatch,
    EIo,

    // operations, exit 5
    EShowRequired,
    EShowTooMany,
    EHoldUnknown,
    EHoldDiscreteValue,
    EProjectEmpty,
    ESliceInterpolateDiscrete,
    EProjectOperatorMissing,
    EProjectOperatorUnknown,
    EProjectQuantile,
    EProjectAxisHeld,
    EProjectAxisUnknown,
    EPanelAxisHeld,
    EPanelValues,
    ESupportThreshold,
    ELevelsetNotGrid,
    ELevelsetEmpty,
    ELevelsetIsovalue,
    EChannelUnknown,
    EChannelRangeInvalid,
    EColormapBanned,
    EColormapUnknown,
    EMappingNotAllowed,

    // uncertainty, exit 6
    EUncertaintyNotSupplied,
    EUncertaintyCorrelatedUnsupported,
    EUncertaintyNonlinearOperator,
    EUncertaintyInvalid,
    EUncertaintyKindUnknown,

    // render and export, exit 7
    ERenderUnavailable,
    ERenderFailed,
    EExportTableMismatch,
    ECaptionFieldEmpty,
    ECaptionOverflow,

    // verify, exit 8
    EVerifySceneMismatch,
    EVerifyBufferMismatch,
    EVerifyImageMismatch,
    EVerifyTableMismatch,
    EVerifyDatasetMismatch,
    EVerifyRenderMismatch,

    // lint, exit 9
    ELintBannedTerm,
    ELintAllowlist,
    ELintForbiddenFile,

    // budget, exit 10
    EBudgetVertices,
    EBudgetTriangles,
    EBudgetSamples,
    EBudgetPanels,
    EBudgetTime,
    EBudgetLeanRows,

    // lean, exit 11
    ELeanToolchainMissing,
    ELeanLibraryUnknown,
    ELeanUnsupportedOperator,
    ELeanLiteralMismatch,
    ELeanBuildFailed,

    // internal, exit 1
    EInternal,
}

impl ErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EUnspecifiedUsage => "E_USAGE",
            Self::EOutputExists => "E_OUTPUT_EXISTS",
            Self::EMetadataMissing => "E_METADATA_MISSING",
            Self::EMetadataInvalid => "E_METADATA_INVALID",
            Self::EMetadataFieldsMissing => "E_METADATA_FIELDS_MISSING",
            Self::EAxisUnknown => "E_AXIS_UNKNOWN",
            Self::EAxisDomain => "E_AXIS_DOMAIN",
            Self::EAxisCoords => "E_AXIS_COORDS",
            Self::EAxisSize => "E_AXIS_SIZE",
            Self::EAxisNoRole => "E_AXIS_NO_ROLE",
            Self::EUnitMissing => "E_UNIT_MISSING",
            Self::EUnitMismatch => "E_UNIT_MISMATCH",
            Self::EOperatorNotApplicable => "E_OPERATOR_NOT_APPLICABLE",
            Self::EDatasetNotFound => "E_DATASET_NOT_FOUND",
            Self::EDatasetUnreadable => "E_DATASET_UNREADABLE",
            Self::EDatasetHashMismatch => "E_DATASET_HASH_MISMATCH",
            Self::EDatasetUnparsable => "E_DATASET_UNPARSABLE",
            Self::EDatasetUnsupportedSubset => "E_DATASET_UNSUPPORTED_SUBSET",
            Self::EDatasetKindMismatch => "E_DATASET_KIND_MISMATCH",
            Self::EIo => "E_IO",
            Self::EShowRequired => "E_SHOW_REQUIRED",
            Self::EShowTooMany => "E_SHOW_TOO_MANY",
            Self::EHoldUnknown => "E_HOLD_UNKNOWN",
            Self::EHoldDiscreteValue => "E_HOLD_DISCRETE_VALUE",
            Self::EProjectEmpty => "E_PROJECT_EMPTY",
            Self::ESliceInterpolateDiscrete => "E_SLICE_INTERPOLATE_DISCRETE",
            Self::EProjectOperatorMissing => "E_PROJECT_OPERATOR_MISSING",
            Self::EProjectOperatorUnknown => "E_PROJECT_OPERATOR_UNKNOWN",
            Self::EProjectQuantile => "E_PROJECT_QUANTILE",
            Self::EProjectAxisHeld => "E_PROJECT_AXIS_HELD",
            Self::EProjectAxisUnknown => "E_PROJECT_AXIS_UNKNOWN",
            Self::EPanelAxisHeld => "E_PANEL_AXIS_HELD",
            Self::EPanelValues => "E_PANEL_VALUES",
            Self::ESupportThreshold => "E_SUPPORT_THRESHOLD",
            Self::ELevelsetNotGrid => "E_LEVELSET_NOT_GRID",
            Self::ELevelsetEmpty => "E_LEVELSET_EMPTY",
            Self::ELevelsetIsovalue => "E_LEVELSET_ISOVALUE",
            Self::EChannelUnknown => "E_CHANNEL_UNKNOWN",
            Self::EChannelRangeInvalid => "E_CHANNEL_RANGE_INVALID",
            Self::EColormapBanned => "E_COLORMAP_BANNED",
            Self::EColormapUnknown => "E_COLORMAP_UNKNOWN",
            Self::EMappingNotAllowed => "E_MAPPING_NOT_ALLOWED",
            Self::EUncertaintyNotSupplied => "E_UNCERTAINTY_NOT_SUPPLIED",
            Self::EUncertaintyCorrelatedUnsupported => "E_UNCERTAINTY_CORRELATED_UNSUPPORTED",
            Self::EUncertaintyNonlinearOperator => "E_UNCERTAINTY_NONLINEAR_OPERATOR",
            Self::EUncertaintyInvalid => "E_UNCERTAINTY_INVALID",
            Self::EUncertaintyKindUnknown => "E_UNCERTAINTY_KIND_UNKNOWN",
            Self::ERenderUnavailable => "E_RENDER_UNAVAILABLE",
            Self::ERenderFailed => "E_RENDER_FAILED",
            Self::EExportTableMismatch => "E_EXPORT_TABLE_MISMATCH",
            Self::ECaptionFieldEmpty => "E_CAPTION_FIELD_EMPTY",
            Self::ECaptionOverflow => "E_CAPTION_OVERFLOW",
            Self::EVerifySceneMismatch => "E_VERIFY_SCENE_MISMATCH",
            Self::EVerifyBufferMismatch => "E_VERIFY_BUFFER_MISMATCH",
            Self::EVerifyImageMismatch => "E_VERIFY_IMAGE_MISMATCH",
            Self::EVerifyTableMismatch => "E_VERIFY_TABLE_MISMATCH",
            Self::EVerifyDatasetMismatch => "E_VERIFY_DATASET_MISMATCH",
            Self::EVerifyRenderMismatch => "E_VERIFY_RENDER_MISMATCH",
            Self::ELintBannedTerm => "E_LINT_BANNED_TERM",
            Self::ELintAllowlist => "E_LINT_ALLOWLIST",
            Self::ELintForbiddenFile => "E_LINT_FORBIDDEN_FILE",
            Self::EBudgetVertices => "E_BUDGET_VERTICES",
            Self::EBudgetTriangles => "E_BUDGET_TRIANGLES",
            Self::EBudgetSamples => "E_BUDGET_SAMPLES",
            Self::EBudgetPanels => "E_BUDGET_PANELS",
            Self::EBudgetTime => "E_BUDGET_TIME",
            Self::EBudgetLeanRows => "E_BUDGET_LEAN_ROWS",
            Self::ELeanToolchainMissing => "E_LEAN_TOOLCHAIN_MISSING",
            Self::ELeanLibraryUnknown => "E_LEAN_LIBRARY_UNKNOWN",
            Self::ELeanUnsupportedOperator => "E_LEAN_UNSUPPORTED_OPERATOR",
            Self::ELeanLiteralMismatch => "E_LEAN_LITERAL_MISMATCH",
            Self::ELeanBuildFailed => "E_LEAN_BUILD_FAILED",
            Self::EInternal => "E_INTERNAL",
        }
    }

    pub const fn exit_code(self) -> i32 {
        match self {
            Self::EInternal => 1,
            Self::EUnspecifiedUsage | Self::EOutputExists => 2,
            Self::EMetadataMissing
            | Self::EMetadataInvalid
            | Self::EMetadataFieldsMissing
            | Self::EAxisUnknown
            | Self::EAxisDomain
            | Self::EAxisCoords
            | Self::EAxisSize
            | Self::EAxisNoRole
            | Self::EUnitMissing
            | Self::EUnitMismatch
            | Self::EOperatorNotApplicable => 3,
            Self::EDatasetNotFound
            | Self::EDatasetUnreadable
            | Self::EDatasetHashMismatch
            | Self::EDatasetUnparsable
            | Self::EDatasetUnsupportedSubset
            | Self::EDatasetKindMismatch
            | Self::EIo => 4,
            Self::EShowRequired
            | Self::EShowTooMany
            | Self::EHoldUnknown
            | Self::EHoldDiscreteValue
            | Self::EProjectEmpty
            | Self::ESliceInterpolateDiscrete
            | Self::EProjectOperatorMissing
            | Self::EProjectOperatorUnknown
            | Self::EProjectQuantile
            | Self::EProjectAxisHeld
            | Self::EProjectAxisUnknown
            | Self::EPanelAxisHeld
            | Self::EPanelValues
            | Self::ESupportThreshold
            | Self::ELevelsetNotGrid
            | Self::ELevelsetEmpty
            | Self::ELevelsetIsovalue
            | Self::EChannelUnknown
            | Self::EChannelRangeInvalid
            | Self::EColormapBanned
            | Self::EColormapUnknown
            | Self::EMappingNotAllowed => 5,
            Self::EUncertaintyNotSupplied
            | Self::EUncertaintyCorrelatedUnsupported
            | Self::EUncertaintyNonlinearOperator
            | Self::EUncertaintyInvalid
            | Self::EUncertaintyKindUnknown => 6,
            Self::ERenderUnavailable
            | Self::ERenderFailed
            | Self::EExportTableMismatch
            | Self::ECaptionFieldEmpty
            | Self::ECaptionOverflow => 7,
            Self::EVerifySceneMismatch
            | Self::EVerifyBufferMismatch
            | Self::EVerifyImageMismatch
            | Self::EVerifyTableMismatch
            | Self::EVerifyDatasetMismatch
            | Self::EVerifyRenderMismatch => 8,
            Self::ELintBannedTerm | Self::ELintAllowlist | Self::ELintForbiddenFile => 9,
            Self::EBudgetVertices
            | Self::EBudgetTriangles
            | Self::EBudgetSamples
            | Self::EBudgetPanels
            | Self::EBudgetTime
            | Self::EBudgetLeanRows => 10,
            Self::ELeanToolchainMissing
            | Self::ELeanLibraryUnknown
            | Self::ELeanUnsupportedOperator
            | Self::ELeanLiteralMismatch
            | Self::ELeanBuildFailed => 11,
        }
    }
}

/// Warnings (22.5): never change exit status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WarningCode {
    WClipped,
    WDuplicates,
    WBlockedCells,
    WCoarseResample,
    WCaptionWide,
    WEmpty,
    WExtraColumns,
    WCvdLow,
    WPanelEmpty,
}

impl WarningCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WClipped => "W_CLIPPED",
            Self::WDuplicates => "W_DUPLICATES",
            Self::WBlockedCells => "W_BLOCKED_CELLS",
            Self::WCoarseResample => "W_COARSE_RESAMPLE",
            Self::WCaptionWide => "W_CAPTION_WIDE",
            Self::WEmpty => "W_EMPTY",
            Self::WExtraColumns => "W_EXTRA_COLUMNS",
            Self::WCvdLow => "W_CVD_LOW",
            Self::WPanelEmpty => "W_PANEL_EMPTY",
        }
    }
}

#[derive(Debug, Error)]
#[error("{code}: {message}", code = self.code.as_str())]
pub struct Error {
    pub code: ErrorCode,
    pub message: String,
    pub fields: BTreeMap<String, String>,
}

impl Error {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fields: BTreeMap::new(),
        }
    }

    pub fn with_field(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(key.into(), value.into());
        self
    }

    pub fn exit_code(&self) -> i32 {
        self.code.exit_code()
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::ErrorCode;

    #[test]
    fn every_error_code_maps_to_documented_exit_status() {
        let cases = [
            (ErrorCode::EInternal, 1),
            (ErrorCode::EUnspecifiedUsage, 2),
            (ErrorCode::EOutputExists, 2),
            (ErrorCode::EMetadataMissing, 3),
            (ErrorCode::EMetadataInvalid, 3),
            (ErrorCode::EMetadataFieldsMissing, 3),
            (ErrorCode::EAxisUnknown, 3),
            (ErrorCode::EAxisDomain, 3),
            (ErrorCode::EAxisCoords, 3),
            (ErrorCode::EAxisSize, 3),
            (ErrorCode::EAxisNoRole, 3),
            (ErrorCode::EUnitMissing, 3),
            (ErrorCode::EUnitMismatch, 3),
            (ErrorCode::EOperatorNotApplicable, 3),
            (ErrorCode::EDatasetNotFound, 4),
            (ErrorCode::EDatasetUnreadable, 4),
            (ErrorCode::EDatasetHashMismatch, 4),
            (ErrorCode::EDatasetUnparsable, 4),
            (ErrorCode::EDatasetUnsupportedSubset, 4),
            (ErrorCode::EDatasetKindMismatch, 4),
            (ErrorCode::EIo, 4),
            (ErrorCode::EShowRequired, 5),
            (ErrorCode::EShowTooMany, 5),
            (ErrorCode::EHoldUnknown, 5),
            (ErrorCode::EHoldDiscreteValue, 5),
            (ErrorCode::EProjectEmpty, 5),
            (ErrorCode::ESliceInterpolateDiscrete, 5),
            (ErrorCode::EProjectOperatorMissing, 5),
            (ErrorCode::EProjectOperatorUnknown, 5),
            (ErrorCode::EProjectQuantile, 5),
            (ErrorCode::EProjectAxisHeld, 5),
            (ErrorCode::EProjectAxisUnknown, 5),
            (ErrorCode::EPanelAxisHeld, 5),
            (ErrorCode::EPanelValues, 5),
            (ErrorCode::ESupportThreshold, 5),
            (ErrorCode::ELevelsetNotGrid, 5),
            (ErrorCode::ELevelsetEmpty, 5),
            (ErrorCode::ELevelsetIsovalue, 5),
            (ErrorCode::EChannelUnknown, 5),
            (ErrorCode::EChannelRangeInvalid, 5),
            (ErrorCode::EColormapBanned, 5),
            (ErrorCode::EColormapUnknown, 5),
            (ErrorCode::EMappingNotAllowed, 5),
            (ErrorCode::EUncertaintyNotSupplied, 6),
            (ErrorCode::EUncertaintyCorrelatedUnsupported, 6),
            (ErrorCode::EUncertaintyNonlinearOperator, 6),
            (ErrorCode::EUncertaintyInvalid, 6),
            (ErrorCode::EUncertaintyKindUnknown, 6),
            (ErrorCode::ERenderUnavailable, 7),
            (ErrorCode::ERenderFailed, 7),
            (ErrorCode::EExportTableMismatch, 7),
            (ErrorCode::ECaptionFieldEmpty, 7),
            (ErrorCode::ECaptionOverflow, 7),
            (ErrorCode::EVerifySceneMismatch, 8),
            (ErrorCode::EVerifyBufferMismatch, 8),
            (ErrorCode::EVerifyImageMismatch, 8),
            (ErrorCode::EVerifyTableMismatch, 8),
            (ErrorCode::EVerifyDatasetMismatch, 8),
            (ErrorCode::EVerifyRenderMismatch, 8),
            (ErrorCode::ELintBannedTerm, 9),
            (ErrorCode::ELintAllowlist, 9),
            (ErrorCode::ELintForbiddenFile, 9),
            (ErrorCode::EBudgetVertices, 10),
            (ErrorCode::EBudgetTriangles, 10),
            (ErrorCode::EBudgetSamples, 10),
            (ErrorCode::EBudgetPanels, 10),
            (ErrorCode::EBudgetTime, 10),
            (ErrorCode::EBudgetLeanRows, 10),
            (ErrorCode::ELeanToolchainMissing, 11),
            (ErrorCode::ELeanLibraryUnknown, 11),
            (ErrorCode::ELeanUnsupportedOperator, 11),
            (ErrorCode::ELeanLiteralMismatch, 11),
            (ErrorCode::ELeanBuildFailed, 11),
        ];

        for (code, expected) in cases {
            assert_eq!(code.exit_code(), expected, "{}", code.as_str());
        }
        assert_eq!(cases.len(), 73);
    }
}
