INSERT IGNORE INTO `sys_menu` (`menu_id`,`parent_id`,`order_num`,`menu_name`,`path`,`menu_type`,`component`,`query`,`perms`) VALUES
(3200,0,40,'资金管理','finance','M',NULL,NULL,NULL),
(3201,3200,1,'积分流水','ledger','C','dnsr1/points/ledger',NULL,'dnsr1:points:ledger:list'),
(3202,3200,2,'积分套餐','packages','C','dnsr1/payment/package',NULL,'dnsr1:payment:package:list'),
(3203,3200,3,'支付订单','orders','C','dnsr1/payment/order',NULL,'dnsr1:payment:order:list'),
(3204,3200,4,'兑换码','codes','C','dnsr1/exchange/index',NULL,'dnsr1:exchange:code:list'),
(3205,3200,5,'实名认证配置','identity','C','dnsr1/realname/config',NULL,'dnsr1:realname:config:list'),
(3206,3200,6,'支付配置','settings','C','dnsr1/config/site','{"tab":"epay"}','dnsr1:system:config:list'),
(2311,2300,37,'购买积分','points','C','dnsr1/center/index','{"tab":"recharge"}',NULL),
(2312,2300,38,'使用记录','ledger','C','dnsr1/center/index','{"tab":"ledger"}',NULL),
(2313,2300,39,'兑换中心','rewards','C','dnsr1/center/index','{"tab":"rewards"}',NULL),
(2314,2300,40,'实名认证','realname','C','dnsr1/center/index','{"tab":"realname"}',NULL);
INSERT IGNORE INTO `sys_role_menu` (`role_id`,`menu_id`) VALUES
(2,2311),(2,2312),(2,2313),(2,2314);
