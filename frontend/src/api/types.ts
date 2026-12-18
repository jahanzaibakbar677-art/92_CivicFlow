import type { components } from './schema';

type S = components['schemas'];

export type Role = S['Role'];
export type Permission = S['Permission'];
export type User = S['User'];
export type AuthResponse = S['AuthResponse'];
export type MeResponse = S['MeResponse'];
export type Municipality = S['Municipality'];
export type PublicMunicipality = S['PublicMunicipality'];
export type Department = S['Department'];
export type Category = S['Category'];
export type CoverageArea = S['CoverageArea'];
export type ServiceRequest = S['ServiceRequest'];
export type RequestDetail = S['RequestDetail'];
export type RequestStatus = S['RequestStatus'];
export type Comment = S['Comment'];
export type StatusChange = S['StatusChange'];
export type Attachment = S['Attachment'];
export type DuplicateCandidate = S['DuplicateCandidate'];
export type RequestLink = S['RequestLink'];
export type WorkOrder = S['WorkOrder'];
export type WorkOrderDetail = S['WorkOrderDetail'];
export type WorkOrderStatus = S['WorkOrderStatus'];
export type Task = S['Task'];
export type Progress = S['Progress'];
export type ResourceLine = S['ResourceLine'];
export type CostSummary = S['CostSummary'];
export type Booking = S['Booking'];
export type Defect = S['Defect'];
export type Inspection = S['Inspection'];
export type InspectionDetail = S['InspectionDetail'];
export type StaffMember = S['StaffMember'];
export type StaffDetail = S['StaffDetail'];
export type Crew = S['Crew'];
export type Assignment = S['Assignment'];
export type Workload = S['Workload'];
export type Equipment = S['Equipment'];
export type Maintenance = S['Maintenance'];
export type Material = S['Material'];
export type Budget = S['Budget'];
export type BudgetLine = S['BudgetLine'];
export type Expenditure = S['Expenditure'];
export type Notification = S['Notification'];
export type DepartmentUpdate = S['DepartmentUpdate'];
export type AuditEntry = S['AuditEntry'];
export type RequestBreakdown = S['RequestBreakdown'];
export type PerformanceStats = S['PerformanceStats'];
export type WorkOrderStats = S['WorkOrderStats'];
export type SatisfactionStats = S['SatisfactionStats'];
export type DepartmentLoad = S['DepartmentLoad'];
export type GeoCell = S['GeoCell'];
export type CountRow = S['CountRow'];

export interface Paged<T> {
  data: T[];
  pagination: { page: number; per_page: number; total: number; total_pages: number };
}
