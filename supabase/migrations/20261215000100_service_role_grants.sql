-- Cho vai trò quản trị (service_role) quyền trên các bảng.
-- Vai trò này chỉ dùng trên máy chủ (script cài đặt, Edge Function), không bao giờ trên trình duyệt.
grant select, insert, update, delete on public.profiles, public.customers, public.deals, public.activities to service_role;
grant usage, select on all sequences in schema public to service_role;
grant usage, select on all sequences in schema public to authenticated;
