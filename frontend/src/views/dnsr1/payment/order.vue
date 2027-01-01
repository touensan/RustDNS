<template>
  <div class="app-container">
    <el-row v-if="false && Number($store.getters.id) === 1 && !$route.meta.ops" :gutter="10" class="mb8">
      <el-button size="small" plain type="primary" :icon="showRegistration ? 'el-icon-back' : 'el-icon-shopping-cart-2'" @click="showRegistration = !showRegistration">
        {{ showRegistration ? '返回支付订单' : '白云一级域名注册' }}
      </el-button>
    </el-row>
    <domain-registration v-if="false && (showRegistration || $route.meta.ops) && Number($store.getters.id) === 1" :key="$route.path" admin :mobile="$store.getters.device === 'mobile'" />
    <template v-else>
      <el-form ref="queryForm" :model="queryParams" size="small" :inline="true" v-show="showSearch" label-width="88px">
        <el-form-item label="订单号" prop="orderNo">
          <el-input v-model="queryParams.orderNo" clearable placeholder="请输入订单号" style="width: 220px" @keyup.enter.native="handleQuery" />
        </el-form-item>
        <el-form-item label="用户ID" prop="userId">
          <el-input v-model="queryParams.userId" clearable placeholder="请输入用户ID" style="width: 160px" @keyup.enter.native="handleQuery" />
        </el-form-item>
        <el-form-item label="状态" prop="status">
          <el-select v-model="queryParams.status" clearable placeholder="请选择状态" style="width: 160px">
            <el-option v-for="item in statusOptions" :key="item.value" :label="item.label" :value="item.value" />
          </el-select>
        </el-form-item>
        <el-form-item>
          <el-button type="primary" icon="el-icon-search" size="mini" @click="handleQuery">搜索</el-button>
          <el-button icon="el-icon-refresh" size="mini" @click="resetQuery">重置</el-button>
        </el-form-item>
      </el-form>

      <el-row :gutter="10" class="mb8">
        <el-button icon="el-icon-refresh" size="small" @click="getList">刷新</el-button>
      </el-row>

      <el-table v-loading="loading" :data="orderList">
        <el-table-column label="订单号" align="center" prop="orderNo" min-width="180" show-overflow-tooltip />
        <el-table-column label="用户" align="center" prop="userName" width="120" />
        <el-table-column label="主题" align="center" prop="subject" min-width="160" show-overflow-tooltip />
        <el-table-column label="金额" align="center" prop="amount" width="110">
          <template slot-scope="scope">{{ formatAmount(scope.row.amount) }}</template>
        </el-table-column>
        <el-table-column label="积分" align="center" prop="points" width="110">
          <template slot-scope="scope">{{ formatPoints(scope.row.points) }}</template>
        </el-table-column>
        <el-table-column label="网关" align="center" prop="gatewayCode" width="100" />
        <el-table-column label="支付方式" align="center" prop="paymentType" width="100" />
        <el-table-column label="状态" align="center" prop="status" width="90">
          <template slot-scope="scope">
            <el-tag :type="optionType(statusOptions, scope.row.status)">{{ optionLabel(statusOptions, scope.row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="通知次数" align="center" prop="notifyCount" width="90" />
        <el-table-column label="支付时间" align="center" prop="paidTime" width="170">
          <template slot-scope="scope">{{ parseTime(scope.row.paidTime) }}</template>
        </el-table-column>
        <el-table-column label="创建时间" align="center" prop="createTime" width="170">
          <template slot-scope="scope">{{ parseTime(scope.row.createTime) }}</template>
        </el-table-column>
        <el-table-column label="操作" fixed="right" align="center" class-name="small-padding fixed-width" width="110">
          <template slot-scope="scope">
            <el-button
              size="mini"
              type="text"
              icon="el-icon-finished"
              :disabled="scope.row.status === 1"
              @click="openSupplement(scope.row)"
              v-hasPermi="['dnsr1:payment:order:supplement']"
            >补单</el-button>
          </template>
        </el-table-column>
      </el-table>

      <pagination v-show="total > 0" :total="total" :page.sync="queryParams.pageNum" :limit.sync="queryParams.pageSize" @pagination="getList" />

    </template>

    <el-dialog title="人工补单" :visible.sync="supplementOpen" width="520px" append-to-body>
      <el-form ref="supplementForm" :model="supplementForm" :rules="supplementRules" label-width="110px">
        <el-form-item label="订单号">
          <el-input v-model="supplementForm.orderNo" disabled />
        </el-form-item>
        <el-form-item label="网关交易号" prop="gatewayTradeNo">
          <el-input v-model="supplementForm.gatewayTradeNo" placeholder="请输入网关交易号" />
        </el-form-item>
        <el-form-item label="补单原因" prop="reason">
          <el-input v-model="supplementForm.reason" type="textarea" :rows="4" placeholder="请输入补单原因" />
        </el-form-item>
      </el-form>
      <div slot="footer" class="dialog-footer">
        <el-button type="primary" @click="submitSupplement">确 定</el-button>
        <el-button @click="supplementOpen = false">取 消</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<script>
import DomainRegistration from '../components/DomainRegistration.vue'
import { listPaymentOrder, supplementPaymentOrder } from '@/api/dnsr1/payment'
import { optionLabel, optionType, paymentStatusOptions } from '../components/options'
import { formatAmount, formatPoints } from '@/utils/dnsr1Format'

export default {
  name: 'Dnsr1PaymentOrder',
  components: { DomainRegistration },
  data() {
    return {
      showRegistration: false,
      loading: true,
      showSearch: true,
      total: 0,
      orderList: [],
      statusOptions: paymentStatusOptions,
      supplementOpen: false,
      supplementForm: {},
      supplementRules: {
        gatewayTradeNo: [{ required: true, message: '网关交易号不能为空', trigger: 'blur' }],
        reason: [{ required: true, message: '补单原因不能为空', trigger: 'blur' }]
      },
      queryParams: {
        pageNum: 1,
        pageSize: 10,
        orderNo: undefined,
        userId: undefined,
        status: undefined
      }
    }
  },
  created() {
    if (!this.$route.meta.ops) this.getList()
  },
  methods: {
    optionLabel,
    optionType,
    formatAmount,
    formatPoints,
    getList() {
      this.loading = true
      listPaymentOrder(this.queryParams).then(response => {
        this.orderList = response.rows || []
        this.total = response.total || 0
        this.loading = false
      }).catch(() => {
        this.loading = false
      })
    },
    handleQuery() {
      this.queryParams.pageNum = 1
      this.getList()
    },
    resetQuery() {
      this.resetForm('queryForm')
      this.handleQuery()
    },
    openSupplement(row) {
      this.supplementForm = { orderNo: row.orderNo, gatewayTradeNo: row.gatewayTradeNo, reason: '' }
      this.supplementOpen = true
    },
    submitSupplement() {
      this.$refs.supplementForm.validate(valid => {
        if (!valid) return
        supplementPaymentOrder(this.supplementForm.orderNo, {
          gatewayTradeNo: this.supplementForm.gatewayTradeNo,
          reason: this.supplementForm.reason
        }).then(() => {
          this.$modal.msgSuccess('补单成功')
          this.supplementOpen = false
          this.getList()
        })
      })
    }
  }
}
</script>
