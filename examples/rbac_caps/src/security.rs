#![allow(dead_code)]

use gritshield::declare_security_caps;

pub struct Admin;
pub struct Manager;
pub struct Operator;
pub struct Auditor;
pub struct Viewer;

pub struct ViewAuditLog;
pub struct ManageBilling;
pub struct RefundOrder;
pub struct DeleteAccount;

// capability -> roles that satisfy it; one place to change who may do what.
declare_security_caps! {
    ViewAuditLog  => [Admin, Manager, Auditor],
    ManageBilling => [Admin, Manager],
    RefundOrder   => [Operator],
    DeleteAccount => [Admin],
}
