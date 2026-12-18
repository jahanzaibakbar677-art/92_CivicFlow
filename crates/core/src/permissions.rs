//! The role/permission matrix. Record-level scope (municipality, department,
//! ownership, assignment) is applied separately by the API's repositories.
use crate::Role;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    ManageMunicipalities,
    ManageAdminSettings,
    ManageDepartments,
    ManageUsers,
    ViewStaff,
    CreateRequest,
    ViewRequests,
    TriageRequests,
    CommentRequests,
    SubmitFeedback,
    ViewWorkOrders,
    ManageWorkOrders,
    ApproveCompletion,
    UpdateProgress,
    ManageWorkforce,
    ViewResources,
    ManageResources,
    RecordUsage,
    ViewInspections,
    ScheduleInspections,
    PerformInspections,
    ViewFinance,
    ManageBudgets,
    RecordExpenditure,
    PublishUpdates,
    ViewAnalytics,
    ViewAudit,
}

impl Role {
    pub fn permissions(self) -> &'static [Permission] {
        use Permission::*;
        match self {
            Role::PlatformAdmin => &[
                ManageMunicipalities,
                ManageAdminSettings,
                ManageDepartments,
                ManageUsers,
                ViewStaff,
                ViewRequests,
                TriageRequests,
                CommentRequests,
                ViewWorkOrders,
                ManageWorkOrders,
                ApproveCompletion,
                UpdateProgress,
                ManageWorkforce,
                ViewResources,
                ManageResources,
                RecordUsage,
                ViewInspections,
                ScheduleInspections,
                ViewFinance,
                ManageBudgets,
                RecordExpenditure,
                PublishUpdates,
                ViewAnalytics,
                ViewAudit,
            ],
            Role::MunicipalAdmin => &[
                ManageAdminSettings,
                ManageDepartments,
                ManageUsers,
                ViewStaff,
                ViewRequests,
                TriageRequests,
                CommentRequests,
                ViewWorkOrders,
                ManageWorkOrders,
                ApproveCompletion,
                UpdateProgress,
                ManageWorkforce,
                ViewResources,
                ManageResources,
                RecordUsage,
                ViewInspections,
                ScheduleInspections,
                ViewFinance,
                ManageBudgets,
                RecordExpenditure,
                PublishUpdates,
                ViewAnalytics,
                ViewAudit,
            ],
            Role::DepartmentManager => &[
                ViewStaff,
                ViewRequests,
                TriageRequests,
                CommentRequests,
                ViewWorkOrders,
                ManageWorkOrders,
                ApproveCompletion,
                UpdateProgress,
                ManageWorkforce,
                ViewResources,
                ManageResources,
                RecordUsage,
                ViewInspections,
                ScheduleInspections,
                ViewFinance,
                RecordExpenditure,
                PublishUpdates,
                ViewAnalytics,
            ],
            Role::Dispatcher => &[
                ViewStaff,
                ViewRequests,
                TriageRequests,
                CommentRequests,
                ViewWorkOrders,
                ManageWorkOrders,
                ManageWorkforce,
                ViewResources,
                ViewInspections,
                ScheduleInspections,
                ViewAnalytics,
            ],
            Role::FieldWorker => &[ViewRequests, ViewWorkOrders, UpdateProgress, ViewResources, RecordUsage],
            Role::Inspector => &[ViewRequests, ViewWorkOrders, ViewInspections, PerformInspections],
            Role::Citizen => &[CreateRequest, ViewRequests, CommentRequests, SubmitFeedback],
            Role::Auditor => &[
                ViewStaff,
                ViewRequests,
                ViewWorkOrders,
                ViewResources,
                ViewInspections,
                ViewFinance,
                ViewAnalytics,
                ViewAudit,
            ],
        }
    }

    pub fn can(self, permission: Permission) -> bool {
        self.permissions().contains(&permission)
    }

    /// Roles an actor with this role may create or modify.
    pub fn may_manage(self, target: Role) -> bool {
        match self {
            Role::PlatformAdmin => true,
            Role::MunicipalAdmin => !matches!(target, Role::PlatformAdmin | Role::MunicipalAdmin),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auditor_is_strictly_read_only() {
        for p in Role::Auditor.permissions() {
            assert!(format!("{p:?}").starts_with("View"), "{p:?} is not a read permission");
        }
    }

    #[test]
    fn citizens_cannot_reach_staff_functions() {
        for p in [Permission::TriageRequests, Permission::ViewStaff, Permission::ViewAudit, Permission::ViewFinance] {
            assert!(!Role::Citizen.can(p));
        }
    }

    #[test]
    fn only_inspectors_perform_inspections() {
        let who: Vec<_> = Role::ALL.iter().filter(|r| r.can(Permission::PerformInspections)).collect();
        assert_eq!(who, vec![&Role::Inspector]);
    }

    #[test]
    fn municipal_admin_cannot_escalate_privileges() {
        assert!(!Role::MunicipalAdmin.may_manage(Role::PlatformAdmin));
        assert!(!Role::MunicipalAdmin.may_manage(Role::MunicipalAdmin));
        assert!(Role::MunicipalAdmin.may_manage(Role::Dispatcher));
        assert!(!Role::DepartmentManager.may_manage(Role::Citizen));
    }
}
