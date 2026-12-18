use serde::{Deserialize, Serialize};

/// Declares a string enum stored as TEXT in PostgreSQL and as snake_case in JSON.
macro_rules! text_enum {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type, utoipa::ToSchema)]
        #[sqlx(type_name = "text")]
        pub enum $name {
            $(#[serde(rename = $text)] #[sqlx(rename = $text)] $variant),+
        }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            pub fn as_str(self) -> &'static str { match self { $($name::$variant => $text),+ } }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.as_str()) }
        }
    };
}

text_enum!(Role {
    PlatformAdmin => "platform_admin", MunicipalAdmin => "municipal_admin",
    DepartmentManager => "department_manager", Dispatcher => "dispatcher",
    FieldWorker => "field_worker", Inspector => "inspector",
    Citizen => "citizen", Auditor => "auditor",
});
text_enum!(AccountStatus { Active => "active", Suspended => "suspended", Deactivated => "deactivated" });
text_enum!(Priority { Low => "low", Medium => "medium", High => "high", Urgent => "urgent" });
text_enum!(Severity { Minor => "minor", Moderate => "moderate", Major => "major", Critical => "critical" });
text_enum!(RequestStatus {
    Submitted => "submitted", UnderReview => "under_review", InfoRequested => "info_requested",
    Approved => "approved", Rejected => "rejected", InProgress => "in_progress",
    Resolved => "resolved", Closed => "closed", Cancelled => "cancelled", Duplicate => "duplicate",
});
text_enum!(WorkOrderStatus {
    Draft => "draft", Scheduled => "scheduled", InProgress => "in_progress", OnHold => "on_hold",
    PendingInspection => "pending_inspection", Rework => "rework",
    Completed => "completed", Cancelled => "cancelled",
});
text_enum!(TaskStatus { Pending => "pending", InProgress => "in_progress", Done => "done", Skipped => "skipped" });
text_enum!(EquipmentStatus { Available => "available", Maintenance => "maintenance", Retired => "retired" });
text_enum!(InspectionStatus { Scheduled => "scheduled", Passed => "passed", Failed => "failed", Cancelled => "cancelled" });
text_enum!(ItemResult { Pending => "pending", Pass => "pass", Fail => "fail", NotApplicable => "not_applicable" });
text_enum!(ExpenseCategory {
    Material => "material", Labor => "labor", Equipment => "equipment",
    Contractor => "contractor", Other => "other",
});
text_enum!(LinkType { Duplicate => "duplicate", Related => "related" });
